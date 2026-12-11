"""Hand values shared with the Rust unit tests in ``acd_core::aero_buildup``."""

import numpy as np
import pytest

from acd_mdo import aero_buildup as ab


def test_flat_plate_and_form_factors():
    assert ab.cf_turbulent(1e7, 0.0) == pytest.approx(0.455 / 7**2.58, rel=1e-12)
    assert ab.cf_laminar(1e6) == pytest.approx(0.001328, rel=1e-12)
    assert ab.form_factor({"form": "lifting", "tc": 0.12, "sweep_max_t_deg": 0.0}, 0.0) == pytest.approx(1 + 0.6 / 0.3 * 0.12 + 100 * 0.12**4)
    assert ab.form_factor({"form": "fuselage", "fineness": 8.0, "legacy_form_factor": True}, 0.3) == pytest.approx(1 + 60 / 512 + 0.02)
    assert ab.form_factor({"form": "nacelle", "fineness": 5.0}, 0.3) == pytest.approx(1.07)


def test_wave_drag_and_k1():
    assert ab.wave_drag(0.6, 0.87, 0.10, 30.0, 0.4) == 0.0
    assert ab.wave_drag(1.05, 0.87, 0.10, 30.0, 0.4) > ab.wave_drag(0.95, 0.87, 0.10, 30.0, 0.4) > 0
    assert ab.k1(8.0, 0.0) == pytest.approx(1 / (np.pi * 8 * (1.78 * (1 - 0.045 * 8**0.68) - 0.64)))


def test_parasite_sums_and_is_complex_step_exact():
    b = {
        "components": [
            {"name": "wing", "form": "lifting", "tc": 0.12, "sweep_max_t_deg": 0.0, "s_wet": 32.64, "length": 1.4},
            {"name": "fuselage", "form": "fuselage", "fineness": 6.0, "s_wet": 22.0, "length": 7.5},
        ],
        "misc_d_over_q": 0.1,
        "leakage_fraction": 0.05,
        "roughness": ab.ROUGHNESS["smooth_paint"],
    }
    d = ab.parasite(b, 16.0, 0.2, 1500.0)
    assert d["cd0"] == pytest.approx((sum(c["cd0"] for c in d["components"]) + d["misc"]) * 1.05, rel=1e-12)
    h = 1e-30
    cs = ab.parasite(b, 16.0 + 1j * h, 0.2, 1500.0)["cd0"].imag / h
    fd = (ab.parasite(b, 16.0 * (1 + 1e-6), 0.2, 1500.0)["cd0"] - ab.parasite(b, 16.0 * (1 - 1e-6), 0.2, 1500.0)["cd0"]) / (2e-6 * 16.0)
    assert cs == pytest.approx(fd, rel=1e-5)
