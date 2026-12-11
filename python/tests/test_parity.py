"""The Python physics must reproduce the Rust engine exactly (golden files from acd-core)."""

import json
from pathlib import Path

import pytest

from acd_mdo import physics as ph

DATA = Path(__file__).parent / "data"


@pytest.mark.parametrize("case", ["fighter", "turboprop"])
def test_envelope_matches_rust(case, fighter, turboprop):
    p = fighter if case == "fighter" else turboprop[0]
    g = json.loads((DATA / f"{case}_rust.json").read_text())
    names = [c["name"] for c in p["constraints"] if c["type"] in ph.THRUST_TYPES]
    assert names == g["constraint_names"]
    for pt in g["curve"]:
        req, _, per = ph.envelope(p, pt["ws"])
        for (_, mine), theirs in zip(per, pt["per_constraint"]):
            if theirs is None:
                assert mine is None
            else:
                assert mine == pytest.approx(theirs, rel=1e-12)
        if pt["objective"] is not None:
            s = ph.size(p, pt["ws"], req)
            assert s["w0"] == pytest.approx(pt["objective"], rel=1e-12)
    limits = {c["name"]: float(ph.evaluate(c, p["aero"], p["propulsion"], 1.0).required) for c in p["constraints"] if c["type"] in ph.WS_TYPES}
    for name, v in g["wing_loading_limits"]:
        assert limits[name] == pytest.approx(v, rel=1e-12)


@pytest.mark.parametrize("case", ["fighter", "turboprop"])
def test_optimum_matches_rust(case, fighter, turboprop):
    from acd_mdo.optimize import run

    p = fighter if case == "fighter" else turboprop[0]
    g = json.loads((DATA / f"{case}_rust.json").read_text())
    r = run(p, {"check_totals": False, "sensitivities": False}, reference=g["design"])
    assert r["status"] == "optimal"
    assert r["design"]["w0"] == pytest.approx(g["design"]["w0"], rel=1e-7)
    assert r["design"]["ws"] == pytest.approx(g["design"]["ws"], rel=1e-5)
    assert r["design"]["loading"] == pytest.approx(g["design"]["loading"], rel=1e-5)
    assert r["reference"]["physics_parity"]["objective_rel_diff"] < 1e-12
    # The gradient optimizer must never do worse than the Rust 1-D search.
    assert r["reference"]["objective_rel_improvement"] > -1e-8
