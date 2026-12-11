"""Make the user guide's figures from real engine output, styled like the desktop app.

Run after ``run_examples.py``. Theory figures call the Python engine's physics module
(``python/acd_mdo/physics.py``), which the test suite holds equal to the Rust engine to 1e-12,
so every curve in the guide is the curve the app computes.

    python docs/tools/make_figures.py            # writes docs/_static/figures/
"""

from __future__ import annotations

import csv
import json
import sys
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib import font_manager  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
GEN = ROOT / "docs" / "_generated"
FIG = ROOT / "docs" / "_static" / "figures"
sys.path.insert(0, str(ROOT / "python"))

from acd_mdo import physics  # noqa: E402
from acd_mdo.project import load  # noqa: E402

# --- App look (egui 0.33 dark visuals) ------------------------------------------------
PANEL = "#1b1b1b"       # panel_fill
PLOT_BG = "#0a0a0a"     # extreme_bg_color (plot background)
GRID = "#3c3c3c"        # separators
TEXT = "#b4b4b4"        # widget text
TEXT_STRONG = "#f0f0f0"
ENVELOPE = "#28a046"    # "feasible above" line in the app
DESIGN = "#ffdc00"      # design point marker in the app
# Categorical order, validated for the dark plot surface (CVD-safe adjacent pairs).
SERIES = ["#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#9887ef", "#eb6263"]

for f in ("Ubuntu-Light.ttf", "Hack-Regular.ttf"):
    p = ROOT / "docs" / "_static" / "fonts" / f
    if p.exists():
        font_manager.fontManager.addfont(str(p))

plt.rcParams.update({
    "figure.facecolor": PANEL, "axes.facecolor": PLOT_BG, "savefig.facecolor": PANEL,
    "axes.edgecolor": GRID, "axes.labelcolor": TEXT, "xtick.color": TEXT, "ytick.color": TEXT,
    "text.color": TEXT, "grid.color": GRID, "grid.linewidth": 0.6, "axes.grid": True,
    "font.family": ["Ubuntu", "DejaVu Sans"], "font.size": 10.5, "axes.titlesize": 12,
    "axes.titlecolor": TEXT_STRONG, "legend.facecolor": PANEL, "legend.edgecolor": GRID,
    "legend.fontsize": 9, "lines.linewidth": 2.0, "axes.prop_cycle": plt.cycler(color=SERIES),
    "figure.dpi": 100, "savefig.dpi": 160, "axes.spines.top": False, "axes.spines.right": False,
})

LB = 0.45359237
PSF = 4.4482216152605 / 0.09290304
FT = 0.3048


def save(fig, name: str) -> None:
    FIG.mkdir(parents=True, exist_ok=True)
    fig.savefig(FIG / f"{name}.png", bbox_inches="tight")
    plt.close(fig)
    print(f"  {name}.png")


def imperial(p: dict) -> bool:
    return p.get("units", "imperial") == "imperial"


# --- Example figures ------------------------------------------------------------------

def diagram(name: str) -> None:
    sol = json.loads((GEN / name / "acd" / "solution.json").read_text())
    raw, _ = load(ROOT / "examples" / f"{name}.toml")
    imp = imperial(raw)
    k = 1 / PSF if imp else 1.0
    ws = np.array([c["ws"] for c in sol["curve"]]) * k
    fig, ax = plt.subplots(figsize=(8.4, 5.0))
    n_thrust = len(sol["constraint_names"])
    for i, cname in enumerate(sol["constraint_names"]):
        y = np.array([np.nan if c["per_constraint"][i] is None else c["per_constraint"][i] for c in sol["curve"]])
        ax.plot(ws, y, color=SERIES[i % len(SERIES)], lw=1.6, label=cname)
    env = np.array([np.nan if c["required"] is None else c["required"] for c in sol["curve"]])
    ax.plot(ws, env, color=ENVELOPE, lw=3.2, label="feasible above")
    ws_hi = ws[-1] / k
    for j, (lname, lim) in enumerate(sol["wing_loading_limits"]):
        if lim <= ws_hi * 1.0001:
            ax.axvline(lim * k, color=SERIES[(n_thrust + j) % len(SERIES)], ls="--", lw=1.4, label=lname)
    top = np.nanmax(env) * 1.25 if np.isfinite(np.nanmax(env)) else None
    if top:
        ax.fill_between(ws, env, top, color=ENVELOPE, alpha=0.08, lw=0)
        ax.set_ylim(0, top)
    d = sol.get("design")
    if d:
        ax.plot([d["ws"] * k], [d["loading"]], "o", ms=10, color=DESIGN, mec=PLOT_BG, mew=2, label="design point", zorder=5)
    ax.set_xlabel(f"W/S ({'psf' if imp else 'N/m²'})")
    ax.set_ylabel(sol["axis_label"])
    ax.set_title(sol["name"])
    ax.legend(loc="upper left", bbox_to_anchor=(1.01, 1.0))
    save(fig, f"diagram-{name}")


def surface(name: str) -> None:
    sol = json.loads((GEN / name / "acd" / "solution.json").read_text())
    raw, _ = load(ROOT / "examples" / f"{name}.toml")
    imp = imperial(raw)
    k = 1 / PSF if imp else 1.0
    km = 1 / LB if imp else 1.0
    s = sol["surface"]
    X, Y = np.meshgrid(np.array(s["ws"]) * k, np.array(s["loading"]))
    Z = np.array([np.nan if v is None else v * km for v in s["objective"]]).reshape(len(s["loading"]), len(s["ws"]))
    cap = np.nanpercentile(Z, 95)
    Z = np.where(Z > cap, np.nan, Z)
    fig = plt.figure(figsize=(8.4, 5.6))
    ax = fig.add_subplot(projection="3d")
    ax.set_facecolor(PANEL)
    for a in (ax.xaxis, ax.yaxis, ax.zaxis):
        a.set_pane_color((0.04, 0.04, 0.04, 1.0))
        a._axinfo["grid"]["color"] = GRID
    ax.plot_surface(X, Y, Z, cmap="cividis", linewidth=0, antialiased=True, alpha=0.95)
    env = [(c["ws"] * k, c["required"], c["objective"] * km) for c in sol["curve"]
           if c["required"] is not None and c.get("objective") is not None and c["objective"] * km <= cap]
    if env:
        e = np.array(env)
        ax.plot(e[:, 0], e[:, 1], e[:, 2], color=ENVELOPE, lw=2.5, label="constraint envelope")
    d = sol.get("design")
    if d:
        ax.scatter([d["ws"] * k], [d["loading"]], [d["objective"] * km], s=70, color=DESIGN, edgecolor=PLOT_BG, depthshade=False, label="minimum", zorder=10)
    ax.set_xlabel(f"W/S ({'psf' if imp else 'N/m²'})", labelpad=8)
    ax.set_ylabel(sol["axis_label"], labelpad=8)
    ax.set_zlabel(f"{sol['objective_label']} ({'lb' if imp else 'kg'})", labelpad=10)
    ax.view_init(elev=28, azim=-128)
    ax.legend(loc="upper left")
    ax.set_title(f"{sol['name']}: {sol['objective_label']} over the design space")
    save(fig, f"surface-{name}")


def buildup(name: str) -> None:
    mdo = json.loads((GEN / name / "mdo" / "mdo.json").read_text())
    raw, _ = load(ROOT / "examples" / f"{name}.toml")
    imp = imperial(raw)
    km = 1 / LB if imp else 1.0
    d = mdo["design"]
    parts = [("Payload", d["payload"]), ("Fuel", d["fuel"]), ("Wing", d["wing"]), ("Engine", d["engine"]), ("Other empty", d["fixed"])]
    fig, ax = plt.subplots(figsize=(8.4, 1.9))
    left = 0.0
    total = sum(v for _, v in parts)
    for i, (lab, v) in enumerate(parts):
        ax.barh([0], [v * km], left=left, color=SERIES[i], edgecolor=PANEL, linewidth=2, height=0.55)
        if v / total > 0.07:
            ax.text(left + v * km / 2, 0, f"{lab}\n{v * km:,.0f}", ha="center", va="center", fontsize=9, color=PLOT_BG)
        left += v * km
    ax.set_yticks([])
    ax.grid(axis="y", visible=False)
    ax.set_xlim(0, left)
    ax.set_xlabel(f"Takeoff weight buildup ({'lb' if imp else 'kg'}), total {left:,.0f}")
    ax.legend([plt.Rectangle((0, 0), 1, 1, color=SERIES[i]) for i in range(len(parts))], [p[0] for p in parts],
              loc="upper center", bbox_to_anchor=(0.5, -0.55), ncol=5, frameon=False)
    save(fig, f"buildup-{name}")


def sensitivities(name: str, top: int = 12) -> None:
    mdo = json.loads((GEN / name / "mdo" / "mdo.json").read_text())
    rows = sorted((r for r in mdo["sensitivities"] if r["elasticity"] is not None), key=lambda r: -abs(r["elasticity"]))[:top]
    rows = rows[::-1]
    fig, ax = plt.subplots(figsize=(8.4, 0.34 * len(rows) + 1.0))
    vals = [r["elasticity"] for r in rows]
    ax.barh(range(len(rows)), vals, color=[SERIES[0] if v > 0 else SERIES[1] for v in vals], height=0.6)
    ax.set_yticks(range(len(rows)), [r["label"] for r in rows], fontsize=9)
    ax.axvline(0, color=TEXT, lw=0.8)
    ax.set_xlabel("Elasticity: % change in the optimum objective per 1 % change in the input")
    ax.set_title(f"{mdo['project']}: what drives the optimum" if isinstance(mdo.get("project"), str) else "What drives the optimum")
    save(fig, f"sensitivities-{name}")


def pareto(name: str) -> None:
    mdo = json.loads((GEN / name / "mdo" / "mdo.json").read_text())
    par = mdo.get("pareto")
    if not par or not par.get("points"):
        return
    raw, _ = load(ROOT / "examples" / f"{name}.toml")
    imp = imperial(raw)
    a, b = par["objectives"]
    pts = [p for p in par["points"] if p.get("feasible")]

    def conv(key, v):
        if key in ("takeoff_weight", "empty_weight", "fuel_weight"):
            return v / LB if imp else v, "lb" if imp else "kg"
        if key == "installed":
            if physics.is_propeller(raw["propulsion"]):
                return (v / 745.7, "hp") if imp else (v / 1000, "kW")
            return (v / 4.4482216152605, "lbf") if imp else (v / 1000, "kN")
        if key == "wing_area":
            return (v / 0.09290304, "ft²") if imp else (v, "m²")
        return v, ""

    xs, xu = zip(*[conv(a, p[a]) for p in pts])
    ys, yu = zip(*[conv(b, p[b]) for p in pts])
    fig, ax = plt.subplots(figsize=(7.0, 4.4))
    ax.plot(xs, ys, "-", color=SERIES[0], lw=2)
    ax.plot(xs, ys, "o", color=SERIES[0], ms=8, mec=PLOT_BG, mew=2)
    ax.set_xlabel(f"{a.replace('_', ' ')} ({xu[0]})")
    ax.set_ylabel(f"installed {'power' if physics.is_propeller(raw['propulsion']) else 'thrust'} ({yu[0]})" if b == "installed" else f"{b.replace('_', ' ')} ({yu[0]})")
    ax.set_title("Pareto front (epsilon-constraint)")
    save(fig, f"pareto-{name}")


def parametric(name: str) -> None:
    mdo = json.loads((GEN / name / "mdo" / "mdo.json").read_text())
    raw, _ = load(ROOT / "examples" / f"{name}.toml")
    imp = imperial(raw)
    km = 1 / LB if imp else 1.0
    conv = {"length": (1 / FT, "ft") if imp else (1, "m"), "speed": ((3600 / 1852), "kt") if imp else (1, "m/s"),
            "time": (1 / 3600, "h"), "mass": (km, "lb" if imp else "kg")}
    for i, st in enumerate(mdo.get("parametric") or []):
        rows = [r for r in st["rows"] if r.get("feasible")]
        if not rows:
            continue
        f, u = conv.get(st.get("dim") or "", (1, ""))
        x = [r["value"] * f for r in rows]
        fig, ax1 = plt.subplots(1, 2, figsize=(9.6, 3.8))
        ax1[0].plot(x, [r["w0"] * km for r in rows], "o-", color=SERIES[0], mec=PLOT_BG, mew=1.5, ms=7)
        ax1[0].set_ylabel(f"optimum takeoff weight ({'lb' if imp else 'kg'})")
        ax1[1].plot(x, [r["loading"] for r in rows], "o-", color=SERIES[1], mec=PLOT_BG, mew=1.5, ms=7)
        ax1[1].set_ylabel(physics.axis_label(raw["propulsion"]) + " at the optimum")
        for a in ax1:
            a.set_xlabel(f"{st['label']}" + (f" ({u})" if u else ""))
        fig.suptitle(f"Parametric study: {st['label']}", color=TEXT_STRONG)
        fig.tight_layout()
        save(fig, f"parametric-{name}-{i}")


# --- Theory figures -------------------------------------------------------------------

def theory() -> None:
    h = np.linspace(0, 20000, 300)
    fig, ax = plt.subplots(figsize=(7.0, 4.2))
    at = [physics.isa(x) for x in h]
    ax.plot([a.theta for a in at], h / 1000, label="θ = T/T₀")
    ax.plot([a.delta for a in at], h / 1000, label="δ = p/p₀")
    ax.plot([a.sigma for a in at], h / 1000, label="σ = ρ/ρ₀")
    ax.axhline(11, color=GRID, ls=":", lw=1)
    ax.text(0.02, 11.3, "tropopause, 11 km", fontsize=9)
    ax.set_xlabel("ratio to sea-level standard")
    ax.set_ylabel("geopotential altitude (km)")
    ax.legend()
    ax.set_title("International Standard Atmosphere")
    save(fig, "theory-isa")

    m = np.linspace(0.0, 2.0, 200)
    kinds = [("high_bypass", {"throttle_ratio": 1.07}, "High-bypass turbofan", 0.9),
             ("low_bypass_max", {"throttle_ratio": 1.0}, "Low-bypass, maximum (A/B)", 2.0),
             ("low_bypass_dry", {"throttle_ratio": 1.0}, "Low-bypass, military (dry)", 2.0),
             ("turbojet", {"throttle_ratio": 1.0, "military": False}, "Turbojet, maximum", 2.0)]
    fig, axs = plt.subplots(2, 2, figsize=(9.6, 6.6), sharey=True)
    for ax, (kind, extra, title, mmax) in zip(axs.flat, kinds):
        mm = m[m <= mmax]
        for j, alt in enumerate([0, 3000, 6000, 9000, 11000, 13000]):
            ax.plot(mm, [physics.alpha({"kind": kind, **extra}, alt, x) for x in mm], color=SERIES[j], lw=1.6, label=f"{alt / 1000:g} km")
        ax.set_title(title)
        ax.set_xlabel("flight Mach number")
        ax.set_ylim(0, 1.6)
    axs[0, 0].set_ylabel("thrust lapse α")
    axs[1, 0].set_ylabel("thrust lapse α")
    axs[0, 0].legend(fontsize=8)
    fig.suptitle("Installed thrust lapse (Mattingly et al., Eqs. 2.52 to 2.55)", color=TEXT_STRONG)
    fig.tight_layout()
    save(fig, "theory-lapse")

    h = np.linspace(0, 9000, 200)
    fig, ax = plt.subplots(figsize=(7.0, 4.0))
    ax.plot(h / FT / 1000, [physics.alpha({"kind": "propeller", "lapse": "piston"}, x, 0.0) for x in h], label="piston: σ − (1 − σ)/7.55")
    for j, mach in enumerate([0.2, 0.4, 0.6]):
        ax.plot(h / FT / 1000, [physics.alpha({"kind": "propeller", "lapse": "pressure_ratio"}, x, mach) for x in h], color=SERIES[j + 1], label=f"pressure ratio δ₀, M = {mach}")
    ax.set_xlabel("altitude (1000 ft)")
    ax.set_ylabel("power lapse")
    ax.legend()
    ax.set_title("Shaft-power lapse models")
    save(fig, "theory-prop-lapse")

    # Cruise master-equation anatomy.
    aero = {"cd0": 0.02, "k1": 0.12, "k2": 0.0}
    a = physics.isa(9144.0)
    v = 0.85 * a.sound_speed
    q = 0.5 * a.density * v * v
    ws = np.linspace(1000, 7000, 300)
    para = q * aero["cd0"] / ws
    ind = aero["k1"] * ws / q
    fig, ax = plt.subplots(figsize=(7.4, 4.4))
    ax.plot(ws / PSF, para, color=SERIES[0], label="parasite term q·CD0/(W/S)")
    ax.plot(ws / PSF, ind, color=SERIES[1], label="induced term K1·(W/S)/q")
    ax.plot(ws / PSF, para + ind, color=ENVELOPE, lw=3, label="T/W required (β = α = 1)")
    wopt = q * np.sqrt(aero["cd0"] / aero["k1"])
    ax.plot([wopt / PSF], [2 * np.sqrt(aero["cd0"] * aero["k1"])], "o", color=DESIGN, ms=9, mec=PLOT_BG, mew=2, label="minimum 2√(K1·CD0) at W/S = q√(CD0/K1)")
    ax.set_ylim(0, 0.35)
    ax.set_xlabel("W/S (psf)")
    ax.set_ylabel("T/W")
    ax.legend()
    ax.set_title("Cruise at M 0.85, 30,000 ft: the two drag terms")
    save(fig, "theory-cruise-anatomy")

    # Takeoff: T/W vs W/S for several ground-roll lengths (fighter aero, sea level).
    fighter, _ = load(ROOT / "examples" / "fighter.toml")
    prop = fighter["propulsion"]
    ws = np.linspace(40 * PSF, 120 * PSF, 200)
    fig, ax = plt.subplots(figsize=(7.4, 4.4))
    for j, dist in enumerate([1200, 1500, 2000, 3000, 4000]):
        c = {"name": "", "type": "takeoff_roll", "altitude": 0.0, "distance": dist * FT, "mu": 0.04,
             "liftoff_speed_factor": 1.2, "rotation_time": 3.0, "beta": 1.0, "cdr": 0.0}
        y = []
        for w in ws:
            e = physics.evaluate(c, fighter["aero"], prop, w)
            y.append(np.nan if e.impossible else float(e.required))
        ax.plot(ws / PSF, y, color=SERIES[j], label=f"{dist:,} ft")
    ax.set_xlabel("W/S (psf)")
    ax.set_ylabel("T_SL/W_TO")
    ax.legend(title="takeoff distance")
    ax.set_title("Takeoff constraint (Mattingly Case 6), lightweight fighter aero")
    save(fig, "theory-takeoff")

    # Mission coupling: fuel fraction and cruise L/D vs W/S for the fighter.
    ws = np.linspace(30 * PSF, 140 * PSF, 200)
    ff = [physics.fuel_fraction(fighter, w)["fuel_fraction"] for w in ws]
    ld = [physics.fuel_fraction(fighter, w)["segments"][2]["l_over_d"] for w in ws]
    fig, ax = plt.subplots(1, 2, figsize=(9.6, 3.8))
    ax[0].plot(ws / PSF, ld, color=SERIES[0])
    ax[0].set_ylabel("cruise L/D (outbound leg)")
    ax[1].plot(ws / PSF, ff, color=SERIES[1])
    ax[1].set_ylabel("mission fuel fraction (with reserve)")
    for a_ in ax:
        a_.set_xlabel("W/S (psf)")
    fig.suptitle("How wing loading reaches the mission: lightweight fighter", color=TEXT_STRONG)
    fig.tight_layout()
    save(fig, "theory-mission-coupling")

    # Weight closure along the envelope.
    for name in ("fighter",):
        sol = json.loads((GEN / name / "acd" / "solution.json").read_text())
        pts = [(c["ws"] / PSF, c["objective"] / LB) for c in sol["curve"] if c.get("objective") is not None]
        if pts:
            p_ = np.array(pts)
            fig, ax = plt.subplots(figsize=(7.4, 4.2))
            ax.plot(p_[:, 0], p_[:, 1], color=ENVELOPE, lw=2.5, label="takeoff weight on the envelope")
            d = sol["design"]
            ax.plot([d["ws"] / PSF], [d["objective"] / LB], "o", color=DESIGN, ms=9, mec=PLOT_BG, mew=2, label="minimum")
            ax.set_xlabel("W/S (psf)")
            ax.set_ylabel("takeoff weight (lb)")
            ax.legend()
            ax.set_title("Objective along the constraint envelope (1-D search)")
            save(fig, "theory-envelope-objective")


def main() -> int:
    print("Figures:")
    for name in ("fighter", "turboprop_trainer", "tactical_airlifter", "male_uav"):
        diagram(name)
        surface(name)
        buildup(name)
        sensitivities(name)
        pareto(name)
        parametric(name)
    theory()
    return 0


if __name__ == "__main__":
    sys.exit(main())
