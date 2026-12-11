"""Constraint-diagram physics, mirroring ``acd-core`` line for line.

Every function here accepts real or complex inputs so OpenMDAO can take complex-step
derivatives through it. Branch decisions use the real part only.

References are the same as in the Rust engine: the master equation and takeoff roll follow
Mattingly, Heiser and Pratt, *Aircraft Engine Design* 2e (Sec. 2.2, Case 6, Eqs. 2.23 to 2.26),
lapse models follow Sec. 2.3.2, Eqs. 2.52 to 2.55.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

G0 = 9.80665
R_AIR = 287.05287
GAMMA = 1.4
T0 = 288.15
P0 = 101_325.0
RHO0 = 1.225
LAPSE = 0.0065


def _re(x) -> float:
    return float(np.real(x))


@dataclass
class Atmosphere:
    temperature: object
    pressure: object
    density: object
    sound_speed: object
    theta: object
    delta: object
    sigma: object


def isa(h) -> Atmosphere:
    """ISA at geopotential altitude ``h`` (m), clamped to 0..32 km like the Rust engine."""
    hr = _re(h)
    if hr < 0.0:
        h = 0.0 * h
    elif hr > 32_000.0:
        h = 0.0 * h + 32_000.0
    t11 = T0 - LAPSE * 11_000.0
    p11 = P0 * (t11 / T0) ** (G0 / (LAPSE * R_AIR))
    if _re(h) <= 11_000.0:
        t = T0 - LAPSE * h
        p = P0 * (t / T0) ** (G0 / (LAPSE * R_AIR))
    elif _re(h) <= 20_000.0:
        t = t11 + 0.0 * h
        p = p11 * np.exp(-G0 * (h - 11_000.0) / (R_AIR * t11))
    else:
        p20 = p11 * np.exp(-G0 * 9_000.0 / (R_AIR * t11))
        t = t11 + 0.001 * (h - 20_000.0)
        p = p20 * (t / t11) ** (-G0 / (0.001 * R_AIR))
    rho = p / (R_AIR * t)
    return Atmosphere(t, p, rho, np.sqrt(GAMMA * R_AIR * t), t / T0, p / P0, rho / RHO0)


# ---------------------------------------------------------------------------------------
# Propulsion


def alpha(prop: dict, h, m):
    """Installed thrust (or power) lapse at altitude ``h`` (m) and Mach ``m``."""
    a = isa(h)
    ram = 1.0 + 0.2 * m * m
    theta0 = a.theta * ram
    delta0 = a.delta * ram**3.5
    kind = prop["kind"]
    if kind == "propeller":
        if prop.get("lapse", "piston") == "piston":
            return a.sigma - (1.0 - a.sigma) / 7.55
        return delta0
    tr = prop["throttle_ratio"]
    below = _re(theta0) <= _re(tr)
    if kind == "high_bypass":
        base = 1.0 - 0.49 * np.sqrt(m)
        return delta0 * base if below else delta0 * (base - 3.0 * (theta0 - tr) / (1.5 + m))
    if kind == "low_bypass_dry":
        return 0.6 * delta0 if below else 0.6 * delta0 * (1.0 - 3.8 * (theta0 - tr) / theta0)
    if kind == "low_bypass_max":
        return delta0 if below else delta0 * (1.0 - 3.5 * (theta0 - tr) / theta0)
    if kind == "turbojet":
        sm = np.sqrt(m)
        if not prop.get("military", False):
            base = 1.0 - 0.3 * (theta0 - 1.0) - 0.1 * sm
            return delta0 * base if below else delta0 * (base - 1.5 * (theta0 - tr) / theta0)
        if below:
            return 0.8 * delta0 * (1.0 - 0.16 * sm)
        return 0.8 * delta0 * (1.0 - 0.16 * sm - 24.0 * (theta0 - tr) / ((9.0 + m) * theta0))
    raise ValueError(f"unknown propulsion kind {kind}")


def is_propeller(prop: dict) -> bool:
    return prop["kind"] == "propeller"


def axis_label(prop: dict) -> str:
    return "P/W (W/N)" if is_propeller(prop) else "T/W"


# ---------------------------------------------------------------------------------------
# Constraints

THRUST_TYPES = ("cruise", "turn", "climb", "specific_excess_power", "takeoff_roll")
WS_TYPES = ("stall", "landing_roll")

ALPHA_FLOOR = 1e-4
SG_FLOOR_FRACTION = 0.05


@dataclass
class ConstraintEval:
    """Result of evaluating one constraint at a wing loading.

    ``required`` is the thrust (or power) loading for loading-type constraints and the
    wing-loading ceiling (N/m2) for wing-loading-type ones. ``impossible`` reproduces the Rust
    engine's ``Limit::Impossible``. ``aux`` holds smooth feasibility functions (``<= 0`` when the
    condition is physically reachable) that the optimizer uses instead of the hard flag.
    """

    kind: str  # "loading" | "max_ws"
    required: object
    impossible: bool = False
    aux: dict = field(default_factory=dict)
    detail: dict = field(default_factory=dict)


def _mach_speed(h, mach, speed):
    a = isa(h)
    if mach is not None:
        return mach, mach * a.sound_speed
    if speed is not None:
        return speed / a.sound_speed, speed
    return 0.0, 0.0


def thrust_to_weight_inst(aero: dict, q, v, w, n, ps, cd_extra):
    cl = n * w / q
    return q / w * (aero["k1"] * cl * cl + aero["k2"] * cl + aero["cd0"] + cd_extra) + ps / v


def _finish(prop, beta, h, m, v, t_w, ev: ConstraintEval, track_lapse: bool = False) -> ConstraintEval:
    al = alpha(prop, h, m)
    ev.detail["alpha"] = al
    if track_lapse:
        # Only the takeoff lapse moves with wing loading (through V_TO); elsewhere a
        # non-positive lapse is a property of the requirement, reported before optimizing.
        ev.aux["thrust_lapse"] = ALPHA_FLOOR / al - 1.0 if _re(al) > 0 else 1.0 + 0.0 * al
    if _re(al) <= 0.0:
        ev.impossible = True
        al = ALPHA_FLOOR + 0.0 * al
    t_sl = beta / al * t_w
    ev.required = t_sl * v / prop["eta"] if is_propeller(prop) else t_sl
    return ev


def evaluate(c: dict, aero: dict, prop: dict, ws) -> ConstraintEval:
    """Evaluate constraint ``c`` at takeoff wing loading ``ws`` (N/m2)."""
    t = c["type"]
    beta = c["beta"]
    w = beta * ws
    if t == "stall":
        rho = isa(c["altitude"]).density
        return ConstraintEval("max_ws", 0.5 * rho * c["speed"] ** 2 * aero["cl_max_clean"] / beta)
    if t == "landing_roll":
        rho = isa(c["altitude"]).density
        v_td = np.sqrt(2.0 * c["decel_g"] * G0 * c["distance"])
        v_s = v_td / c["touchdown_speed_factor"]
        return ConstraintEval("max_ws", 0.5 * rho * v_s * v_s * aero["cl_max_landing"] / beta)
    if t == "takeoff_roll":
        ev = ConstraintEval("loading", None)
        a = isa(c["altitude"])
        k = c["liftoff_speed_factor"]
        mu = c["mu"]
        v_s = np.sqrt(2.0 * w / (a.density * aero["cl_max_takeoff"]))
        v_to = k * v_s
        s_r = c["rotation_time"] * v_to
        s_g = c["distance"] - s_r
        ev.aux["rotation_distance"] = s_r / ((1.0 - SG_FLOOR_FRACTION) * c["distance"]) - 1.0
        ev.detail.update(v_to=v_to, s_ground=s_g, s_rotation=s_r)
        if _re(s_g) <= 0.0:
            ev.impossible = True
        if _re(s_g) < SG_FLOOR_FRACTION * _re(c["distance"]):
            s_g = 0.0 * s_g + SG_FLOOR_FRACTION * c["distance"]
        cl = aero["cl_max_takeoff"] / (k * k)
        psi = aero["cd0"] + aero["delta_cd0_takeoff"] + c["cdr"] + aero["k1"] * cl * cl + aero["k2"] * cl - mu * cl
        x = psi * k * k * beta / aero["cl_max_takeoff"]
        e = s_g * a.density * G0 * psi / w
        if abs(_re(e)) < 1e-9:
            big_a = beta * v_to * v_to / (2.0 * G0 * s_g)
        else:
            big_a = x / -np.expm1(-e)
        m = 0.7 * v_to / a.sound_speed
        ev.detail["mach"] = m
        _finish(prop, beta, c["altitude"], m, 0.7 * v_to, big_a / beta + mu, ev, track_lapse=True)
        return ev
    # Master-equation family.
    h = c["altitude"]
    m, v = _mach_speed(h, c.get("mach"), c.get("speed"))
    n = c.get("n", 1.0) if t in ("turn", "specific_excess_power") else 1.0
    ps = {"climb": c.get("rate"), "specific_excess_power": c.get("ps")}.get(t, 0.0)
    ev = ConstraintEval("loading", None)
    q = 0.5 * isa(h).density * v * v
    cl = n * w / q
    ev.detail.update(cl=cl, q=q, mach=m, speed=v)
    ev.aux["lift_coefficient"] = cl / aero["cl_max_clean"] - 1.0
    if _re(cl) > _re(aero["cl_max_clean"]):
        ev.impossible = True
    t_w = thrust_to_weight_inst(aero, q, v, w, n, ps, c["cdr"])
    _finish(prop, beta, h, m, v, t_w, ev)
    return ev


# ---------------------------------------------------------------------------------------
# Mission and sizing


def fuel_fraction(p: dict, ws) -> dict:
    aero = p["aero"]
    beta = 1.0
    segs = []
    for s in p["mission"]:
        ld = None
        if s["type"] == "fixed":
            frac = s["fraction"]
        elif s["type"] == "cruise":
            a = isa(s["altitude"])
            if s.get("mach") is not None:
                v = s["mach"] * a.sound_speed
            else:
                v = s["speed"]
            q = 0.5 * a.density * v * v
            cl = beta * ws / q
            cd = aero["cd0"] + aero["k1"] * cl * cl + aero["k2"] * cl
            ld = cl / cd
            frac = np.exp(-s["range"] * s["sfc"] / (v * ld))
        else:
            ld = 0.5 / np.sqrt(aero["cd0"] * aero["k1"])
            frac = np.exp(-s["endurance"] * s["sfc"] / ld)
        beta = beta * frac
        segs.append({"name": s["name"], "fraction": frac, "l_over_d": ld})
    return {
        "segments": segs,
        "end_fraction": beta,
        "fuel_fraction": p["masses"]["fuel_reserve_factor"] * (1.0 - beta),
    }


DENOM_MIN = 0.02


def size(p: dict, ws, loading, fuel_frac=None) -> dict:
    """Weight closure. Mirrors ``acd_core::sizing::size`` (``ok`` is False where it returns None)."""
    m = p["masses"]
    if fuel_frac is None:
        fuel_frac = fuel_fraction(p, ws)["fuel_fraction"]
    wing_frac = m["wing_mass_per_area"] * G0 / ws
    engine_frac = loading / m["engine_specific"]
    denom = 1.0 - fuel_frac - m["fixed_fraction"] - wing_frac - engine_frac
    w0 = m["payload"] / denom
    out = {
        "ok": _re(denom) > DENOM_MIN,
        "denominator": denom,
        "w0": w0,
        "payload": m["payload"] + 0.0 * w0,
        "fuel": w0 * fuel_frac,
        "wing": w0 * wing_frac,
        "engine": w0 * engine_frac,
        "fixed": w0 * m["fixed_fraction"],
    }
    out["empty"] = out["wing"] + out["engine"] + out["fixed"]
    out["wing_area"] = w0 * G0 / ws
    out["installed"] = loading * w0 * G0
    return out


def objective_value(sized: dict, name: str):
    return {
        "takeoff_weight": sized["w0"],
        "empty_weight": sized["empty"],
        "fuel_weight": sized["fuel"],
        "wing_area": sized["wing_area"],
        "installed": sized["installed"],
    }[name]


# ---------------------------------------------------------------------------------------
# Rust-equivalent envelope (used for starting points and parity checks)


def envelope(p: dict, ws: float) -> tuple[float | None, str | None, list]:
    """Required loading at ``ws`` (None if any constraint is impossible), its driver, per-constraint list."""
    req = 0.0
    driver = None
    per = []
    for c in p["constraints"]:
        if c["type"] in WS_TYPES:
            continue
        ev = evaluate(c, p["aero"], p["propulsion"], ws)
        if ev.impossible:
            per.append((c["name"], None))
            req = None
            continue
        per.append((c["name"], float(ev.required)))
        if req is not None and ev.required > req:
            req, driver = float(ev.required), c["name"]
    return req, driver, per


def wing_loading_cap(p: dict) -> tuple[float, str | None]:
    best = (float("inf"), None)
    for c in p["constraints"]:
        if c["type"] in WS_TYPES:
            v = float(evaluate(c, p["aero"], p["propulsion"], 1.0).required)
            if v < best[0]:
                best = (v, c["name"])
    return best
