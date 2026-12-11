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


def test_rust_wire_format_equals_toml_for_every_example():
    """The bridge sends the serde form of the project (SI numbers, nulls); it must normalise to
    exactly what the TOML file does."""
    from pathlib import Path

    import tomllib

    golden = Path(__file__).parent / "data" / "golden"
    for toml_path in sorted((Path(__file__).parents[2] / "examples").glob("*.toml")):
        from_toml = project.normalise(tomllib.loads(toml_path.read_text(encoding="utf-8")))
        wire = json.loads((golden / f"{toml_path.stem}.json").read_text(encoding="utf-8"))["project"]
        assert project.normalise(wire) == from_toml, toml_path.name


@pytest.mark.parametrize(
    "mutate, message",
    [
        (lambda r: r.update(constraints=[]), "at least one (enabled )?constraint"),
        (lambda r: r["aero"].update(cd0=-1), "positive"),
        (lambda r: r["constraints"][0].update(beta=3.0), "unreasonable beta"),
        (lambda r: r["constraints"][0].update(distance="1500 kg"), "not a length"),
        (lambda r: r["propulsion"].update(kind="rocket"), "propulsion.kind"),
        (lambda r: r["sweep"].update(ws_min=200, ws_max=100), "ws_min < ws_max"),
        (lambda r: r["constraints"][3].pop("mach"), "needs 'mach' or 'speed'"),
        (lambda r: r.update(method="warp"), "method 'warp' is not supported"),
        (lambda r: r.update(weight_model={"kind": "raymer", "class": "zeppelin"}), "weight_model.class"),
        (lambda r: r.update(weight_model={"kind": "roskam_custom", "a": 0.1, "b": -1}), "needs b > 0"),
        (lambda r: r.update(layout="spaceship"), "layout.kind"),
        (lambda r: r.update(layout={"lift_system": "warp"}), "layout.lift_system"),
        (lambda r: r.update(layout={"cd0_factor": -1}), "must be positive"),
        (lambda r: r["mission"][0].update(fraction=1.97), "fraction must be in .0, 1."),
        (lambda r: r["mission"][0].update(fraction=-0.97), "fraction must be in .0, 1."),
        (lambda r: r["masses"].update(wing_mass_per_area=-32.0), "wing_mass_per_area must be positive"),
        (lambda r: r["masses"].update(fuel_reserve_factor=0.5), "fuel_reserve_factor must be at least 1"),
        (lambda r: r["aero"].update(cl_max_landing=260), "cl_max_landing = 260"),
        (lambda r: r.update(propulsion={"kind": "propeller", "eta": 1.6}), r"propulsion.eta must be in \(0, 1\]"),
    ],
)
def test_invalid_projects_are_rejected(fighter_raw, mutate, message):
    mutate(fighter_raw)
    with pytest.raises(project.ProjectError, match=message):
        project.normalise(fighter_raw)


@pytest.mark.parametrize(
    "mutate, field",
    [
        (lambda r: r.update(future_feature=1), "future_feature"),
        (lambda r: r["aero"].update(cl_alpha=5.7), "cl_alpha"),
        (lambda r: r["propulsion"].update(bypass_ratio=5), "bypass_ratio"),
        (lambda r: r["masses"].update(crew=2), "crew"),
        (lambda r: r["mission"][0].update(speed_schedule=1), "speed_schedule"),
        (lambda r: r["constraints"][0].update(flap_setting=20), "flap_setting"),
        (lambda r: r["sweep"].update(adaptive=True), "adaptive"),
        (lambda r: r.update(layout={"kind": "canard", "wingspan": 12.0}), "wingspan"),
        (lambda r: r.update(weight_model={"kind": "raymer", "class": "jet_fighter", "fudge": 1}), "fudge"),
    ],
)
def test_unsupported_fields_fail_loudly_naming_the_field(fighter_raw, mutate, field):
    """A project field the engine does not model must never be silently dropped: the result
    would differ from the Rust engine without any sign of it."""
    mutate(fighter_raw)
    with pytest.raises(project.ProjectError, match=f"unsupported field.*'{field}'"):
        project.normalise(fighter_raw)


def test_every_example_is_fully_supported():
    from pathlib import Path

    for toml_path in sorted((Path(__file__).parents[2] / "examples").glob("*.toml")):
        project.load(toml_path)  # raises on any unsupported field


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
