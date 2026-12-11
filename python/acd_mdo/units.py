"""Unit parsing, mirroring ``crates/acd-core/src/units.rs``.

Project files may give a quantity as a bare number (SI) or a string ``"<number> <unit>"``.
The engine works in SI throughout.
"""

from __future__ import annotations

G0 = 9.80665
_LBF = 4.4482216152605
_FT2 = 0.09290304

UNITS: dict[str, tuple[str, float]] = {
    "m": ("length", 1.0),
    "km": ("length", 1000.0),
    "ft": ("length", 0.3048),
    "in": ("length", 0.0254),
    "nmi": ("length", 1852.0),
    "nm": ("length", 1852.0),
    "mi": ("length", 1609.344),
    "m/s": ("speed", 1.0),
    "kt": ("speed", 1852.0 / 3600.0),
    "kts": ("speed", 1852.0 / 3600.0),
    "km/h": ("speed", 1.0 / 3.6),
    "kph": ("speed", 1.0 / 3.6),
    "mph": ("speed", 0.44704),
    "ft/s": ("speed", 0.3048),
    "fps": ("speed", 0.3048),
    "ft/min": ("speed", 0.3048 / 60.0),
    "fpm": ("speed", 0.3048 / 60.0),
    "kg": ("mass", 1.0),
    "g": ("mass", 0.001),
    "lb": ("mass", 0.45359237),
    "lbm": ("mass", 0.45359237),
    "N": ("force", 1.0),
    "kN": ("force", 1000.0),
    "lbf": ("force", _LBF),
    "s": ("time", 1.0),
    "min": ("time", 60.0),
    "h": ("time", 3600.0),
    "hr": ("time", 3600.0),
    "m2": ("area", 1.0),
    "ft2": ("area", _FT2),
    "N/m2": ("wing_loading", 1.0),
    "Pa": ("wing_loading", 1.0),
    "psf": ("wing_loading", _LBF / _FT2),
    "lbf/ft2": ("wing_loading", _LBF / _FT2),
    "kg/m2": ("wing_loading", G0),
    "1/s": ("sfc", 1.0),
    "1/h": ("sfc", 1.0 / 3600.0),
    "1/hr": ("sfc", 1.0 / 3600.0),
    "lb/lbf/h": ("sfc", 1.0 / 3600.0),
}

# Display conversions (SI value * factor = shown value), as in UnitSystem::show.
DISPLAY = {
    "si": {
        "length": (1.0, "m"),
        "speed": (1.0, "m/s"),
        "mass": (1.0, "kg"),
        "force": (1e-3, "kN"),
        "time": (1 / 3600.0, "h"),
        "area": (1.0, "m²"),
        "wing_loading": (1.0, "N/m²"),
        "sfc": (3600.0, "1/h"),
    },
    "imperial": {
        "length": (1 / 0.3048, "ft"),
        "speed": (3600.0 / 1852.0, "kt"),
        "mass": (1 / 0.45359237, "lb"),
        "force": (1 / _LBF, "lbf"),
        "time": (1 / 3600.0, "h"),
        "area": (1 / _FT2, "ft²"),
        "wing_loading": (_FT2 / _LBF, "psf"),
        "sfc": (3600.0, "1/h"),
    },
}


class UnitError(ValueError):
    pass


def parse_quantity(value, dim: str) -> float:
    """Return ``value`` in SI. Numbers pass through; strings are ``"<number> <unit>"``."""
    if isinstance(value, bool):
        raise UnitError(f"expected a {dim} quantity, got a boolean")
    if isinstance(value, (int, float)):
        return float(value)
    if not isinstance(value, str):
        raise UnitError(f"cannot parse quantity {value!r}")
    text = value.strip()
    parts = text.split(None, 1)
    try:
        number = float(parts[0])
    except (IndexError, ValueError):
        raise UnitError(f"cannot parse quantity '{text}' (expected a number or '<number> <unit>')") from None
    if len(parts) == 1 or not parts[1].strip():
        return number
    unit = parts[1].strip()
    if unit not in UNITS:
        raise UnitError(f"unknown unit '{unit}'")
    udim, factor = UNITS[unit]
    if udim != dim:
        raise UnitError(f"unit '{unit}' is not a {dim}")
    return number * factor


def show(system: str, dim: str, si: float) -> tuple[float, str]:
    factor, label = DISPLAY[system][dim]
    return si * factor, label


def fmt(system: str, dim: str, si: float, digits: int = 1) -> str:
    v, u = show(system, dim, si)
    return f"{v:.{digits}f} {u}"
