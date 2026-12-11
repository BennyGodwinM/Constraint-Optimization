"""Project loading and normalisation.

Accepts either a TOML project file (same schema as the Rust ``acd`` tool, with unit strings)
or the JSON the Rust bridge sends (``serde`` output of ``acd_core::Project``, all SI). Both
become one plain ``dict`` in SI with every default filled in, so the physics code never has
to guess.

Every numeric scalar in the project is also exposed as a *parameter* with a dotted path such
as ``aero.cd0``, ``masses.payload`` or ``constraints.3.distance``. The OpenMDAO model takes
each parameter as an input, which is what makes post-optimal sensitivities and extra design
variables possible.
"""

from __future__ import annotations

import copy
import json
from pathlib import Path

from .units import parse_quantity

try:  # Python 3.11+
    import tomllib
except ModuleNotFoundError:  # pragma: no cover
    import tomli as tomllib  # type: ignore


class ProjectError(ValueError):
    pass


# Dimension of each quantity-valued field (others are dimensionless).
CONSTRAINT_DIMS = {"altitude": "length", "speed": "speed", "rate": "speed", "ps": "speed", "distance": "length"}
SEGMENT_DIMS = {"range": "length", "altitude": "length", "speed": "speed", "sfc": "sfc", "endurance": "time"}
MASS_DIMS = {"payload": "mass"}
SWEEP_DIMS = {"ws_min": "wing_loading", "ws_max": "wing_loading"}

CONSTRAINT_FIELDS = {
    "cruise": {"altitude": None, "mach": "opt", "speed": "opt"},
    "turn": {"altitude": None, "mach": "opt", "speed": "opt", "n": None},
    "climb": {"altitude": None, "mach": "opt", "speed": "opt", "rate": None},
    "specific_excess_power": {"altitude": None, "mach": "opt", "speed": "opt", "n": None, "ps": None},
    "takeoff_roll": {"altitude": None, "distance": None, "mu": 0.04, "liftoff_speed_factor": 1.2, "rotation_time": 3.0},
    "landing_roll": {"altitude": None, "distance": None, "decel_g": 0.4, "touchdown_speed_factor": 1.15},
    "stall": {"altitude": None, "speed": None},
}
SEGMENT_FIELDS = {
    "fixed": {"fraction": None},
    "cruise": {"range": None, "altitude": None, "mach": "opt", "speed": "opt", "sfc": None},
    "loiter": {"endurance": None, "sfc": None},
}
PROPULSION_DEFAULTS = {
    "high_bypass": {"throttle_ratio": 1.07},
    "low_bypass_dry": {"throttle_ratio": 1.0},
    "low_bypass_max": {"throttle_ratio": 1.0},
    "turbojet": {"throttle_ratio": 1.0, "military": False},
    "propeller": {"eta": 0.8, "lapse": "piston"},
}
AERO_DEFAULTS = {"k2": 0.0, "delta_cd0_takeoff": 0.0}
AERO_REQUIRED = ("cd0", "k1", "cl_max_clean", "cl_max_takeoff", "cl_max_landing")
MASS_DEFAULTS = {"fixed_fraction": 0.25, "wing_mass_per_area": 35.0, "engine_specific": 7.0, "fuel_reserve_factor": 1.06}
OBJECTIVES = ("takeoff_weight", "empty_weight", "fuel_weight", "wing_area", "installed")

# Non-numeric fields that are never parameters.
_STRUCTURAL = {"name", "type", "kind", "lapse", "military"}


def _num(where: str, key: str, value, dim: str | None):
    if dim is None:
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            raise ProjectError(f"{where}.{key} must be a number")
        return float(value)
    try:
        return parse_quantity(value, dim)
    except ValueError as e:
        raise ProjectError(f"{where}.{key}: {e}") from None


def _fill(where: str, raw: dict, spec: dict, dims: dict) -> dict:
    out = {}
    for key, default in spec.items():
        if key in raw and raw[key] is not None:
            out[key] = _num(where, key, raw[key], dims.get(key))
        elif default == "opt":
            out[key] = None
        elif default is None:
            raise ProjectError(f"{where} is missing '{key}'")
        else:
            out[key] = float(default)
    return out


def normalise(raw: dict) -> dict:
    """Return a validated, SI, defaults-filled copy of a raw project dict."""
    if not isinstance(raw, dict):
        raise ProjectError("project must be a table")
    p: dict = {"name": str(raw.get("name", "unnamed")), "units": str(raw.get("units", "si")).lower()}
    if p["units"] not in ("si", "imperial"):
        raise ProjectError("units must be 'si' or 'imperial'")
    p["objective"] = str(raw.get("objective", "takeoff_weight"))
    if p["objective"] not in OBJECTIVES[:3]:
        raise ProjectError(f"objective must be one of {OBJECTIVES[:3]}")

    aero_raw = raw.get("aero") or {}
    aero = {}
    for k in AERO_REQUIRED:
        if k not in aero_raw:
            raise ProjectError(f"aero is missing '{k}'")
        aero[k] = _num("aero", k, aero_raw[k], None)
    for k, d in AERO_DEFAULTS.items():
        aero[k] = _num("aero", k, aero_raw.get(k, d), None)
    if aero["cd0"] <= 0 or aero["k1"] <= 0:
        raise ProjectError("aero.cd0 and aero.k1 must be positive")
    p["aero"] = aero

    prop_raw = raw.get("propulsion") or {}
    kind = prop_raw.get("kind")
    if kind not in PROPULSION_DEFAULTS:
        raise ProjectError(f"propulsion.kind must be one of {sorted(PROPULSION_DEFAULTS)}")
    prop = {"kind": kind}
    for k, d in PROPULSION_DEFAULTS[kind].items():
        v = prop_raw.get(k, d)
        if k == "military":
            prop[k] = bool(v)
        elif k == "lapse":
            if v not in ("piston", "pressure_ratio"):
                raise ProjectError("propulsion.lapse must be 'piston' or 'pressure_ratio'")
            prop[k] = v
        else:
            prop[k] = _num("propulsion", k, v, None)
    p["propulsion"] = prop

    m_raw = raw.get("masses") or {}
    if "payload" not in m_raw:
        raise ProjectError("masses is missing 'payload'")
    masses = {"payload": _num("masses", "payload", m_raw["payload"], "mass")}
    for k, d in MASS_DEFAULTS.items():
        masses[k] = _num("masses", k, m_raw.get(k, d), None)
    p["masses"] = masses

    p["mission"] = []
    for i, s in enumerate(raw.get("mission") or []):
        t = s.get("type")
        if t not in SEGMENT_FIELDS:
            raise ProjectError(f"mission[{i}].type must be one of {sorted(SEGMENT_FIELDS)}")
        seg = {"type": t, "name": str(s.get("name", f"segment {i}"))}
        seg.update(_fill(f"mission[{i}]", s, SEGMENT_FIELDS[t], SEGMENT_DIMS))
        if t == "cruise" and seg["mach"] is None and seg["speed"] is None:
            raise ProjectError(f"mission[{i}] needs 'mach' or 'speed'")
        p["mission"].append(seg)

    cons = raw.get("constraints") or []
    if not cons:
        raise ProjectError("at least one constraint is required")
    p["constraints"] = []
    for i, c in enumerate(cons):
        t = c.get("type")
        if t not in CONSTRAINT_FIELDS:
            raise ProjectError(f"constraints[{i}].type must be one of {sorted(CONSTRAINT_FIELDS)}")
        con = {"type": t, "name": str(c.get("name", f"constraint {i}"))}
        con.update(_fill(f"constraints[{i}]", c, CONSTRAINT_FIELDS[t], CONSTRAINT_DIMS))
        con["beta"] = _num(f"constraints[{i}]", "beta", c.get("beta", 1.0), None)
        con["cdr"] = _num(f"constraints[{i}]", "cdr", c.get("cdr", 0.0), None)
        if not (0 < con["beta"] <= 1.2):
            raise ProjectError(f"constraint '{con['name']}' has an unreasonable beta")
        if "mach" in con and con["mach"] is None and con["speed"] is None:
            raise ProjectError(f"constraint '{con['name']}' needs 'mach' or 'speed'")
        p["constraints"].append(con)

    sw = raw.get("sweep") or {}
    sweep = {k: _num("sweep", k, sw[k], dims) for k, dims in SWEEP_DIMS.items() if k in sw}
    if len(sweep) != 2:
        raise ProjectError("sweep needs ws_min and ws_max")
    if not (0 < sweep["ws_min"] < sweep["ws_max"]):
        raise ProjectError("sweep needs 0 < ws_min < ws_max")
    sweep["n_ws"] = int(sw.get("n_ws", 400))
    sweep["n_loading"] = int(sw.get("n_loading", 120))
    sweep["loading_max"] = None if sw.get("loading_max") is None else float(sw["loading_max"])
    p["sweep"] = sweep
    return p


def load(path: str | Path) -> tuple[dict, dict]:
    """Load a ``.toml`` project or a ``.json`` bridge request. Returns ``(project, mdo_options)``."""
    path = Path(path)
    text = path.read_text(encoding="utf-8")
    if path.suffix.lower() == ".json":
        data = json.loads(text)
        return request(data)
    try:
        raw = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise ProjectError(f"project file is not valid: {e}") from None
    return normalise(raw), dict(raw.get("mdo") or {})


def request(data: dict) -> tuple[dict, dict]:
    """Decode a bridge request ``{"project": ..., "options": ...}`` (or a bare project)."""
    if "project" in data:
        return normalise(data["project"]), dict(data.get("options") or {})
    return normalise(data), dict(data.get("mdo") or {})


# ---------------------------------------------------------------------------------------
# Parameters


def parameters(p: dict) -> dict[str, float]:
    """All numeric scalars of a normalised project, keyed by dotted path."""
    out: dict[str, float] = {}
    for sec in ("aero", "propulsion", "masses"):
        for k, v in p[sec].items():
            if k not in _STRUCTURAL and isinstance(v, float):
                out[f"{sec}.{k}"] = v
    for sec in ("mission", "constraints"):
        for i, item in enumerate(p[sec]):
            for k, v in item.items():
                if k not in _STRUCTURAL and isinstance(v, float):
                    out[f"{sec}.{i}.{k}"] = v
    return out


def param_dim(p: dict, path: str) -> str | None:
    parts = path.split(".")
    key = parts[-1]
    if parts[0] == "constraints":
        return CONSTRAINT_DIMS.get(key)
    if parts[0] == "mission":
        return SEGMENT_DIMS.get(key)
    if parts[0] == "masses":
        return MASS_DIMS.get(key)
    return None


def param_label(p: dict, path: str) -> str:
    parts = path.split(".")
    if parts[0] in ("constraints", "mission"):
        return f"{p[parts[0]][int(parts[1])]['name']}: {parts[2]}"
    return path


def with_params(p: dict, values: dict) -> dict:
    """Shallow-structured copy of ``p`` with parameters replaced (values may be complex)."""
    q = {
        "name": p["name"],
        "units": p["units"],
        "objective": p["objective"],
        "aero": dict(p["aero"]),
        "propulsion": dict(p["propulsion"]),
        "masses": dict(p["masses"]),
        "mission": [dict(s) for s in p["mission"]],
        "constraints": [dict(c) for c in p["constraints"]],
        "sweep": p["sweep"],
    }
    for path, v in values.items():
        parts = path.split(".")
        if len(parts) == 2:
            q[parts[0]][parts[1]] = v
        else:
            q[parts[0]][int(parts[1])][parts[2]] = v
    return q


def set_param(p: dict, path: str, value: float) -> dict:
    q = copy.deepcopy(p)
    parts = path.split(".")
    target = q[parts[0]] if len(parts) == 2 else q[parts[0]][int(parts[1])]
    key = parts[-1]
    if key not in target or not isinstance(target[key], float):
        raise ProjectError(f"'{path}' is not a numeric parameter of this project")
    target[key] = float(value)
    return q


def input_name(path: str) -> str:
    """OpenMDAO-safe variable name for a parameter path."""
    return "p__" + path.replace(".", "__")
