import json

import pytest

from acd_mdo import project
from acd_mdo.units import UnitError, fmt, parse_quantity


def test_parses_units_like_rust():
    assert parse_quantity("5000 ft", "length") == pytest.approx(1524.0)
    assert parse_quantity("12", "mass") == 12.0
    assert parse_quantity(12, "mass") == 12.0
    assert parse_quantity("100 psf", "wing_loading") == pytest.approx(4788.0258, abs=1e-2)
    assert parse_quantity("1000 ft/min", "speed") == pytest.approx(5.08)
    with pytest.raises(UnitError, match="not a length"):
        parse_quantity("5 kg", "length")
    with pytest.raises(UnitError, match="unknown unit"):
        parse_quantity("5 furlong", "length")
    with pytest.raises(UnitError):
        parse_quantity("abc", "length")


def test_display_roundtrip():
    assert fmt("imperial", "length", 1524.0) == "5000.0 ft"
    assert fmt("si", "mass", 10.0) == "10.0 kg"


def test_defaults_are_filled(fighter):
    to = fighter["constraints"][0]
    assert to["type"] == "takeoff_roll"
    assert (to["mu"], to["liftoff_speed_factor"], to["rotation_time"]) == (0.04, 1.2, 3.0)
    assert to["distance"] == pytest.approx(1500 * 0.3048)
    assert fighter["aero"]["k2"] == 0.0


def test_rust_json_form_is_accepted(fighter):
    # The Rust bridge sends the serde form: plain SI numbers and nulls for absent options.
    raw = json.loads(json.dumps(fighter))
    raw["constraints"][3]["speed"] = None
    again = project.normalise(raw)
    assert again["constraints"][3]["mach"] == 1.2
    assert again["masses"] == fighter["masses"]


@pytest.mark.parametrize(
    "mutate, message",
    [
        (lambda r: r.update(constraints=[]), "at least one constraint"),
        (lambda r: r["aero"].update(cd0=-1), "positive"),
        (lambda r: r["constraints"][0].update(beta=3.0), "unreasonable beta"),
        (lambda r: r["constraints"][0].update(distance="1500 kg"), "not a length"),
        (lambda r: r["propulsion"].update(kind="rocket"), "propulsion.kind"),
        (lambda r: r["sweep"].update(ws_min=200, ws_max=100), "ws_min < ws_max"),
        (lambda r: r["constraints"][3].update(mach=None, speed=None), "needs 'mach' or 'speed'"),
    ],
)
def test_invalid_projects_are_rejected(fighter, mutate, message):
    raw = json.loads(json.dumps(fighter))
    mutate(raw)
    with pytest.raises(project.ProjectError, match=message):
        project.normalise(raw)


def test_parameters_cover_every_numeric_input(fighter):
    params = project.parameters(fighter)
    assert params["aero.cd0"] == 0.020
    assert params["masses.payload"] == 1800.0
    assert "constraints.0.distance" in params
    assert "mission.2.range" in params
    assert not any(k.endswith((".name", ".type", ".kind")) for k in params)
    # Optional fields that are absent (None) are not parameters.
    assert "constraints.3.speed" not in params
    q = project.set_param(fighter, "aero.cd0", 0.03)
    assert q["aero"]["cd0"] == 0.03 and fighter["aero"]["cd0"] == 0.020
    with pytest.raises(project.ProjectError):
        project.set_param(fighter, "aero.nonsense", 1.0)
