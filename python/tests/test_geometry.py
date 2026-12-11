"""Wing-geometry design variables (``[mdo.geometry]``)."""

import numpy as np
import pytest

from acd_mdo import physics as ph
from acd_mdo.optimize import run
from acd_mdo.project import ProjectError, normalise_geometry

GEO = {"aspect_ratio": 3.5, "sweep": 35.0, "thickness": 0.06, "ar_exponent": 0.785}
DVS = [
    {"param": "geometry.aspect_ratio", "lower": 2.0, "upper": 8.0},
    {"param": "geometry.sweep", "lower": 0.0, "upper": 55.0},
    {"param": "geometry.thickness", "lower": 0.04, "upper": 0.12},
]


def test_reference_geometry_reproduces_the_baseline(fighter):
    base = run(fighter, {})
    same = run(fighter, {"geometry": {**GEO, "wave_drag": False}})
    assert same["design"]["w0"] == pytest.approx(base["design"]["w0"], rel=1e-9)


def test_scales_follow_the_textbook_trends():
    g = normalise_geometry(GEO)
    assert ph.geometry_scales(g)["k1"] == pytest.approx(1.0)
    hi = ph.geometry_scales({**g, "aspect_ratio": 7.0})
    assert hi["k1"] == pytest.approx(0.5)
    assert hi["wing_mass"] > 1.0
    swept = ph.geometry_scales({**g, "sweep": 55.0})
    assert swept["cl_max"] < 1.0 and swept["wing_mass"] > 1.0
    assert ph.geometry_scales({**g, "thickness": 0.12})["wing_mass"] < 1.0


def test_wave_drag_grows_with_mach_and_falls_with_sweep(fighter):
    g = normalise_geometry(GEO)
    p = {**fighter, "geometry": g}
    a = ph.effective_aero(p)
    assert ph.wave_drag(a, 0.5, 0.3) == 0.0
    assert ph.wave_drag(a, 1.1, 0.3) > ph.wave_drag(a, 0.95, 0.3) > 0.0
    more = ph.effective_aero({**fighter, "geometry": {**g, "sweep": 55.0}})
    assert ph.wave_drag(more, 1.0, 0.3) < ph.wave_drag(a, 1.0, 0.3)


def test_geometry_optimisation_is_interior_and_gradients_are_exact(fighter):
    r = run(fighter, {"geometry": GEO, "design_variables": DVS})
    assert r["status"] == "optimal"
    assert r["derivative_check"]["ok"]
    g = r["design"]["geometry"]
    assert 2.0 < g["aspect_ratio"] < 8.0
    assert g["span"] == pytest.approx(np.sqrt(g["aspect_ratio"] * g["wing_area"]))
    assert set(r["design"]["design_variables"]) == {d["param"] for d in DVS}


def test_geometry_input_is_validated(fighter):
    with pytest.raises(ProjectError):
        normalise_geometry({"aspect_ratio": 3.0, "bogus": 1})
    with pytest.raises(ProjectError):
        normalise_geometry({"sweep": 10.0})
    with pytest.raises(ProjectError):
        normalise_geometry({"aspect_ratio": 3.0, "thickness": 0.9})
