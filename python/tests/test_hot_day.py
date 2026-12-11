"""delta_isa, takeoff obstacle clearance, Mattingly Case 7 landing and disabled constraints."""

import copy
from pathlib import Path

import pytest

from acd_mdo import physics as ph
from acd_mdo import project
from acd_mdo.optimize import run

DATA = Path(__file__).parent / "data" / "projects"


@pytest.fixture(scope="module")
def hot():
    return project.load(DATA / "hot_day_landing.toml")[0]


@pytest.fixture(scope="module")
def prop_hot():
    return project.load(DATA / "prop_obstacle_takeoff.toml")[0]


def test_isa_offset_is_exact_at_zero_and_follows_the_gas_law():
    a, b = ph.isa(3000.0), ph.isa_offset(3000.0, 0.0)
    assert (a.density, a.sound_speed, a.theta, a.sigma) == (b.density, b.sound_speed, b.theta, b.sigma)
    hot = ph.isa_offset(3000.0, 20.0)
    assert hot.pressure == a.pressure and hot.density == pytest.approx(a.pressure / (ph.R_AIR * (a.temperature + 20.0)))


def test_book_hot_day_matches_mattingly_aaf_example():
    # Mattingly, Heiser and Pratt Sec. 2.4: 2000 ft PA, 100 F -> delta .9298, theta 1.0796, sigma .8613.
    h = 2000.0 * 0.3048
    d = (100.0 - 32.0) / 1.8 + 273.15 - ph.isa(h).temperature
    a = ph.isa_offset(h, d)
    assert (a.delta, a.theta, a.sigma) == pytest.approx((0.9298, 1.0796, 0.8613), abs=6e-4)


def test_disabled_constraints_are_dropped_and_one_must_remain(hot, fighter_raw):
    assert all("Disabled" not in c["name"] for c in hot["constraints"])
    for c in fighter_raw["constraints"]:
        c["enabled"] = False
    with pytest.raises(project.ProjectError, match="enabled constraint"):
        project.normalise(fighter_raw)


def test_hot_day_raises_the_takeoff_requirement(hot):
    aero = ph.effective_aero(hot)
    c = next(c for c in hot["constraints"] if c["type"] == "takeoff_roll")
    cold = {k: v for k, v in c.items() if k != "delta_isa"}
    ws = 3000.0
    assert ph.evaluate(c, aero, hot["propulsion"], ws).required > ph.evaluate(cold, aero, hot["propulsion"], ws).required


def test_obstacle_clearance_costs_thrust(hot):
    aero = ph.effective_aero(hot)
    c = next(c for c in hot["constraints"] if c["type"] == "takeoff_roll")
    free = {**c, "obstacle_height": None}
    assert ph.evaluate(c, aero, hot["propulsion"], 3000.0).required > ph.evaluate(free, aero, hot["propulsion"], 3000.0).required


def test_mattingly_landing_limit_responds_to_reverse_thrust_and_chute(hot):
    aero = ph.effective_aero(hot)
    c = next(c for c in hot["constraints"] if c["type"] == "landing_roll")
    base = ph.evaluate(c, aero, hot["propulsion"], 3000.0).required
    more = ph.evaluate({**c, "reverse_thrust": 0.2}, aero, hot["propulsion"], 3000.0).required
    chute = ph.evaluate({**c, "chute_cd": 0.1}, aero, hot["propulsion"], 3000.0).required
    assert more > base and chute > base


@pytest.mark.parametrize("name", ["hot", "prop_hot"])
def test_new_constraint_models_optimise_with_exact_gradients(name, hot, prop_hot):
    p = {"hot": hot, "prop_hot": prop_hot}[name]
    r = run(copy.deepcopy(p), {})
    assert r["status"] == "optimal"
    assert r["derivative_check"]["ok"], r["derivative_check"]
