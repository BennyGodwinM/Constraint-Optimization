"""Methods, layouts and weight models: derivatives, sensitivities and behaviour, beyond the
Rust parity checks in test_parity.py."""

from pathlib import Path

import numpy as np
import pytest

from acd_mdo import physics as ph
from acd_mdo import project
from acd_mdo.optimize import MdoError, run
from acd_mdo.project import set_param

EX = Path(__file__).parents[2] / "examples"
QUIET = {"check_totals": False, "sensitivities": False}


def load(name, method=None):
    p, _ = project.load(EX / f"{name}.toml")
    if method:
        p["method"] = method
    return p


EXAMPLES = sorted(f.stem for f in EX.glob("*.toml"))


@pytest.mark.parametrize("name", EXAMPLES)
def test_every_example_optimizes_with_exact_derivatives(name):
    r = run(load(name), {"sensitivities": False})
    assert r["status"] == "optimal", r["kkt"]
    assert r["derivative_check"]["ok"], r["derivative_check"]
    d = r["design"]
    assert d["payload"] + d["fuel"] + d["empty"] == pytest.approx(d["w0"], rel=1e-9)


@pytest.mark.parametrize("name", ["fighter", "class_transport", "weights_raymer", "weights_roskam", "layout_vtol_tiltrotor"])
@pytest.mark.parametrize("method", ["torenbeek", "loftin"])
def test_method_overlays_optimize_with_exact_derivatives(name, method):
    r = run(load(name, method), {"sensitivities": False})
    assert r["status"] == "optimal" and r["derivative_check"]["ok"]
    assert r["model"]["method"] == method


def test_torenbeek_cannot_meet_short_landing_field_and_says_so():
    with pytest.raises(MdoError, match="torenbeek method cannot meet"):
        run(load("layout_stol", "torenbeek"), {})


def test_methods_give_different_but_consistent_answers():
    w0 = {m: run(load("fighter", m), QUIET)["design"]["w0"] for m in ("mattingly", "torenbeek", "loftin")}
    assert len({round(v, 3) for v in w0.values()}) == 3
    assert all(v > 0 for v in w0.values())


@pytest.mark.parametrize(
    "name, param, rel_step",
    [
        ("weights_raymer", "masses.payload", 1e-3),
        ("weights_raymer", "aero.cd0", 1e-3),
        ("weights_raymer", "weight_model.reference_loading", 1e-3),
        ("weights_roskam", "masses.engine_specific", 1e-3),
        ("layout_flying_wing", "layout.k1_factor", 1e-3),
        ("layout_vtol_lift_plus_cruise", "layout.disk_loading", 1e-3),
        ("layout_vtol_tiltrotor", "layout.hover_margin", 1e-3),
        ("layout_stol", "aero.cl_max_landing", 1e-3),
    ],
)
def test_sensitivities_match_reoptimization(name, param, rel_step):
    p = load(name)
    base = run(p, {"check_totals": False})
    s = next((s for s in base["sensitivities"] if s["param"] == param), None)
    assert s is not None, f"{param} is not a parameter of {name}"
    v = s["value"]
    hi = run(set_param(p, param, v * (1 + rel_step)), QUIET)["design"]["w0"]
    lo = run(set_param(p, param, v * (1 - rel_step)), QUIET)["design"]["w0"]
    fd = (hi - lo) / (2 * rel_step * v)
    assert s["derivative"] == pytest.approx(fd, rel=5e-3, abs=1e-6 * base["design"]["w0"])


def test_hover_constraint_drives_the_tiltrotor():
    r = run(load("layout_vtol_tiltrotor"), {"check_totals": False})
    assert any(c["active"] and "Hover" in c["name"] for c in r["constraints"])
    hm = next(s for s in r["sensitivities"] if s["param"] == "layout.hover_margin")
    assert hm["derivative"] > 0, "a larger hover margin must make the aircraft heavier"


def test_stol_adds_ground_roll_constraints_and_lift_system_mass():
    p = load("layout_stol")
    names = [c["name"] for c in p["constraints"]]
    assert any("STOL takeoff roll" in n for n in names) and any("STOL landing roll" in n for n in names)
    r = run(p, QUIET)
    assert r["design"]["lift_system"] == pytest.approx(0.02 * r["design"]["w0"], rel=1e-9)
    assert r["model"]["lift_system"] == "stol"


def test_layout_overrides_replace_defaults():
    base = project.normalise_layout({"kind": "canard"})[0]
    assert base["k1_factor"] == 1.05
    over = project.normalise_layout({"kind": "canard", "k1_factor": 1.2})[0]
    assert over["k1_factor"] == 1.2 and over["cl_max_clean_factor"] == 0.95


def test_statistical_weight_closure_is_exact_and_implicit():
    """The Newton polish must reproduce the Rust fixed point and solve W0 (base - We/W0) = payload."""
    p = load("weights_raymer")
    ws, loading = 3500.0, 0.9
    s = ph.size(p, ws, loading)
    assert s["ok"]
    m = p["masses"]
    lay, model = p["layout"], p["weight_model"]
    base = 1.0 - ph.fuel_fraction(p, ws)["fuel_fraction"] - ph.lift_system_fraction(lay)
    wing_adj = m["wing_mass_per_area"] * lay["wing_mass_factor"] * ph.G0 * (1 / ws - 1 / model["reference_wing_loading"])
    eng_adj = (loading - model["reference_loading"]) / m["engine_specific"]
    f, _ = ph.empty_fraction(model, s["w0"])
    assert s["w0"] * (base - wing_adj - eng_adj - f * lay["empty_weight_factor"]) == pytest.approx(m["payload"], rel=1e-12)


def test_weight_closure_failure_is_flagged_not_hidden():
    p = set_param(load("weights_raymer"), "masses.payload", 1.0e9)
    s = ph.size(p, 3500.0, 0.9)
    assert not s["ok"]


def test_complex_step_through_the_implicit_closure_matches_finite_difference():
    p = load("weights_roskam")
    ws, loading, h = 3500.0, 0.9, 1e-30
    f = lambda x: ph.size(p, ws, x)["w0"]  # noqa: E731
    cs = np.imag(f(loading + 1j * h)) / h
    fd = (f(loading * (1 + 1e-6)) - f(loading * (1 - 1e-6))) / (2e-6 * loading)
    assert cs == pytest.approx(fd, rel=1e-6)


def test_bridge_fixtures_are_rejected_when_a_future_field_appears():
    import json

    g = json.loads((Path(__file__).parent / "data" / "golden" / "fighter.json").read_text(encoding="utf-8"))
    g["project"]["drag_model"] = {"kind": "wave_drag"}
    with pytest.raises(project.ProjectError, match="unsupported field.*'drag_model'"):
        project.normalise(g["project"])


def test_stall_configuration_selects_cl_max():
    p, _ = project.load(Path(__file__).parent / "data" / "projects" / "stall_configurations.toml")
    aero = ph.effective_aero(p)
    limits = {c["configuration"]: float(ph.evaluate(c, aero, p["propulsion"], 1.0).required) for c in p["constraints"] if c["type"] == "stall"}
    assert limits["landing"] / limits["takeoff"] == pytest.approx(
        (110 / 100) ** 2 * (0.8 / 1.0) ** -1 * aero["cl_max_landing"] / aero["cl_max_takeoff"], rel=1e-12
    )
    clean = {"type": "stall", "altitude": 0.0, "speed": 56.6, "beta": 1.0, "cdr": 0.0}
    assert float(ph.evaluate(clean, aero, p["propulsion"], 1.0).required) == pytest.approx(0.5 * 1.225 * 56.6**2 * aero["cl_max_clean"], rel=1e-4)
    assert run(p, {"sensitivities": False})["derivative_check"]["ok"]


def test_stall_configuration_is_validated():
    import tomllib

    raw = tomllib.loads((EX / "fighter.toml").read_text(encoding="utf-8"))
    stall = next(c for c in raw["constraints"] if c["type"] == "stall")
    stall["configuration"] = "gear_down"
    with pytest.raises(project.ProjectError, match="configuration must be one of"):
        project.normalise(raw)


def test_raymer_method_matches_the_hand_calculations(fighter):
    from acd_mdo import physics as ph

    aero = ph.effective_aero(fighter)
    land = {"type": "landing_roll", "altitude": 0.0, "distance": 800.0, "beta": 1.0, "decel_g": 0.4, "touchdown_speed_factor": 1.15}
    # Eq. (5.11): W/S = (800 - 183) sigma CLmax / 5 kg/m2
    ws = ph.evaluate(land, {**aero, "cl_max_landing": 2.4}, fighter["propulsion"], 1.0, "raymer").required
    assert ws / ph.G0 == pytest.approx((800.0 - 183.0) * 2.4 / 5.0 * ph.isa(0.0).sigma, rel=1e-9)
    assert ph.evaluate({**land, "reverse_thrust": 0.1}, {**aero, "cl_max_landing": 2.4}, fighter["propulsion"], 1.0, "raymer").required == pytest.approx(
        ws / 0.66
    )
    # Fig. 5.4 jet line over 50 ft: 2000 ft -> TOP = (2000 + 1117) / 24.5
    to = {"type": "takeoff_roll", "altitude": 0.0, "distance": 2000.0 / 3.2808399, "beta": 1.0, "obstacle_height": 15.24}
    tw = ph.evaluate(to, {**aero, "cl_max_takeoff": 1.8}, fighter["propulsion"], 80.0 * 47.880258, "raymer").required
    assert tw == pytest.approx(80.0 / ((2000.0 + 1117.0) / 24.5 * 1.8 / 1.21), rel=5e-3)


def test_raymer_method_optimises_a_project(turboprop):
    from acd_mdo.optimize import run

    p, _ = turboprop
    r = run({**p, "method": "raymer"}, {})
    assert r["status"] == "optimal" and r["model"]["method"] == "raymer"


def test_nicolai_method_matches_the_hand_calculations(fighter):
    from acd_mdo import physics as ph

    aero = {**ph.effective_aero(fighter), "cl_max_takeoff": 1.0, "cl_max_landing": 2.4}
    # Eq. (6.5): 3000 ft, 3 deg approach, CLmax 2.4 -> 61.84 psf
    land = {"type": "landing_roll", "altitude": 0.0, "distance": 3000.0 / 3.2808399, "beta": 1.0}
    w = ph.evaluate(land, aero, fighter["propulsion"], 1.0, "nicolai").required
    assert w * (1 / 47.880258) == pytest.approx(61.84 * ph.isa(0.0).sigma, abs=0.05)
    # Eq. (6.3) round trip: x = 60 psf, T/W = 0.5 -> S = 3047.1 ft
    sigma = ph.isa(0.0).sigma
    to = {"type": "takeoff_roll", "altitude": 0.0, "distance": (20.9 * 60 / 0.5 + 69.6 * 60**0.5) / 3.2808399, "beta": 1.0}
    tw = ph.evaluate(to, aero, fighter["propulsion"], 60.0 * sigma * 47.880258, "nicolai").required
    assert tw == pytest.approx(0.5, rel=1e-9)
    assert ph.evaluate({**to, "distance": 100.0}, aero, fighter["propulsion"], 4000.0, "nicolai").impossible


def test_nicolai_method_optimises_a_project(fighter):
    r = run({**fighter, "method": "nicolai"}, {})
    assert r["status"] == "optimal" and r["model"]["method"] == "nicolai"


def test_cost_objective_dapca_hand_check_and_optimum():
    p = project.load(EX / "fighter.toml")[0]
    p["cost"] = {"quantity": 300.0, "max_speed_kt": 600.0, "engine_unit_cost": 3.0e6}
    empty = 2000.0
    c = ph.program_cost(p, 4000.0, empty, 80000.0)
    we, v, q = empty * 2.20462262, 600.0, 300.0
    hm = 7.37 * we**0.82 * v**0.484 * q**0.641
    labour = 4.86 * we**0.777 * v**0.894 * q**0.163 * 115 + 5.99 * we**0.777 * v**0.696 * q**0.263 * 118 + hm * 98 + 0.133 * hm * 108
    other = 91.3 * we**0.63 * v**1.3 + 2498 * we**0.325 * v**0.822 * 4**1.21 + 22.1 * we**0.921 * v**0.621 * q**0.799 + 3.0e6 * q
    assert c["program"] == pytest.approx(labour + other, rel=1e-12)
    assert c["unit"] == pytest.approx(c["program"] / q)
    r = run(p, {"objective": "cost", "check_totals": True, "cost": {"quantity": 300}})
    assert r["status"] == "optimal" and r["derivative_check"]["ok"]


def test_jet_engine_cost_follows_raymer_eq_18_8():
    """Raymer 6th ed. Eq. 18.8 (p. 697): 3112 [9.66 T(kN) + 243.25 M + 1.74 Tt(K) - 2228] (mks form, same coefficient as fps)."""
    p = project.load(EX / "fighter.toml")[0]
    p["cost"] = {"max_speed_kt": 600.0, "turbine_inlet_k": 1500.0}
    thrust_n = 2 * 60000.0
    c = ph.program_cost({**p, "cost": {**p["cost"], "engines": 2.0}}, 4000.0, 2000.0, thrust_n, max_mach=1.8)
    book = 3112.0 * (9.66 * 60.0 + 243.25 * 1.8 + 1.74 * 1500.0 - 2228.0)
    assert c["engine_unit"] == pytest.approx(book, rel=6e-3)  # the book's mks constants are rounded
    fps = 3112.0 * (0.043 * 60000.0 / 4.4482216152605 + 243.25 * 1.8 + 0.969 * 1500.0 * 1.8 - 2228.0)
    assert c["engine_unit"] == pytest.approx(fps, rel=1e-6)


def test_roskam_method_matches_the_book_worked_examples(fighter, turboprop):
    from acd_mdo import physics as ph

    aero = {**ph.effective_aero(fighter), "cl_max_takeoff": 1.2, "cl_max_landing": 2.0}
    ft = 3.2808399
    # Sec. 3.2.4: FAR 25 field length 5000 ft at sigma 0.786, W/S 40 psf, CL 1.2 -> T/W 0.32.
    jet = fighter["propulsion"]
    ws40 = 40.0 * 47.880258
    to = {"type": "takeoff_roll", "altitude": 2438.4, "distance": 5000.0 / ft, "beta": 1.0}
    sigma = ph.isa(2438.4).sigma
    tw = ph.evaluate(to, aero, jet, ws40 * 0.786 / sigma, "roskam").required
    assert tw == pytest.approx(0.32, abs=0.005)
    # Eq. (3.16): a 5000 ft landing field needs V_sL = 99.3 kt.
    land = {"type": "landing_roll", "altitude": 0.0, "distance": 5000.0 / ft, "beta": 1.0}
    w = ph.evaluate(land, aero, jet, 1.0, "roskam").required
    vs_kt = np.sqrt(w / (0.5 * ph.isa(0.0).density * 2.0)) / 0.5144444
    assert vs_kt == pytest.approx(99.3, abs=0.1)
    # Sec. 3.2.2 (FAR 23): s_TO = 1500 ft at sigma 0.8616 gives TOP23 = 145.6; W/S 30 psf, CL 1.2 -> W/P = 5.0 lb/hp.
    p, _ = turboprop
    prop = p["propulsion"]
    to23 = {"type": "takeoff_roll", "altitude": 1524.0, "distance": 1500.0 / ft, "beta": 1.0, "obstacle_height": 15.24}
    sig = ph.isa(1524.0).sigma
    pw = ph.evaluate(to23, aero, prop, 30.0 * 47.880258 * 0.8616 / sig, "roskam").required
    assert (745.69987 / 4.448222) / pw == pytest.approx(5.0, abs=0.1)
    assert ph.evaluate({**to, "distance": 0.0}, aero, jet, ws40, "roskam").impossible


def test_roskam_method_optimises_a_project(fighter):
    r = run({**fighter, "method": "roskam"}, {})
    assert r["status"] == "optimal" and r["model"]["method"] == "roskam"
