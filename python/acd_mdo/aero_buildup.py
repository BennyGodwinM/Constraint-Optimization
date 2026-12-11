"""Component drag buildup, mirroring ``acd_core::aero_buildup`` (Raymer ch. 12). SI units, complex-step safe.

Used standalone and for the planned wiring into the sizing closure; ``tests/test_aero_buildup.py``
holds the hand values shared with the Rust unit tests.
"""

from __future__ import annotations

import numpy as np

from . import physics as ph

ROUGHNESS = {
    "camouflage_paint": 1.015e-5,
    "smooth_paint": 0.634e-5,
    "production_sheet_metal": 0.405e-5,
    "polished_sheet_metal": 0.152e-5,
    "smooth_composite": 0.052e-5,
}


def cf_laminar(re):
    return 1.328 / np.sqrt(re)


def cf_turbulent(re, mach):
    return 0.455 / (np.log10(re) ** 2.58 * (1.0 + 0.144 * mach**2) ** 0.65)


def re_cutoff(length, k, mach):
    r = length / k
    return 38.21 * r**1.053 if mach < 0.9 else 44.62 * r**1.053 * mach**1.16


def form_factor(c: dict, mach):
    kind = c["form"]
    if kind == "lifting":
        cs = np.cos(c["sweep_max_t_deg"] * (np.pi / 180.0))
        tc = c["tc"]
        comp = 1.0
        if mach > 0:
            c_m = 1.34 * mach**0.18 * cs**0.28
            comp = c_m if ph._re(c_m) > 1.0 else 1.0  # real-part switch keeps the complex step valid
        return (1.0 + 0.6 / c.get("xc_max", 0.3) * tc + 100.0 * tc**4) * comp
    if kind == "fuselage":
        f = c["fineness"]
        return 1.0 + 60.0 / f**3 + f / 400.0 if c.get("legacy_form_factor") else 0.9 + 5.0 / f**1.5 + f / 400.0
    if kind == "nacelle":
        return 1.0 + 0.35 / c["fineness"]
    raise ValueError(f"unknown form '{kind}'")


def parasite(b: dict, s_ref, mach, altitude=0.0, delta_isa=0.0) -> dict:
    a = ph.isa_offset(altitude, delta_isa)
    v = mach * a.sound_speed
    mu = 1.458e-6 * a.temperature**1.5 / (a.temperature + 110.4)
    total, rows = 0.0, []
    for c in b["components"]:
        re = a.density * v * c["length"] / mu
        k = b.get("roughness")
        if k is not None:
            cut = re_cutoff(c["length"], k, mach)
            re = cut if ph._re(re) > cut else re
        lam = c.get("laminar", 0.0)
        cf = lam * cf_laminar(re) + (1.0 - lam) * cf_turbulent(re, mach)
        ff = form_factor(c, mach)
        cd0 = cf * ff * c.get("q", 1.0) * c["s_wet"] / s_ref
        total = total + cd0
        rows.append({"name": c["name"], "reynolds": re, "cf": cf, "form_factor": ff, "cd0": cd0})
    misc = b.get("misc_d_over_q", 0.0) / s_ref
    leak = b.get("leakage_fraction", 0.0) * (total + misc)
    return {"components": rows, "misc": misc, "leakage": leak, "cd0": total + misc + leak}


def k1(aspect_ratio, le_sweep_deg):
    return 1.0 / (np.pi * aspect_ratio * ph.oswald_efficiency(aspect_ratio, le_sweep_deg))


def mach_drag_divergence(kappa, tc, sweep_deg, cl):
    c = np.cos(sweep_deg * (np.pi / 180.0))
    return kappa / c - tc / c**2 - cl / (10.0 * c**3)


def wave_drag(mach, kappa, tc, sweep_deg, cl):
    mcrit = mach_drag_divergence(kappa, tc, sweep_deg, cl) - (0.1 / 80.0) ** (1.0 / 3.0)
    return 20.0 * (mach - mcrit) ** 4 if ph._re(mach) > ph._re(mcrit) else 0.0 * mach


def with_geometry(b: dict, g: dict) -> dict:
    """Couple the buildup to the MDO wing geometry (``[mdo.geometry]``).

    The wing components (``g["wing_components"]``; default: every lifting component whose name contains "wing", else the
    first lifting one) take the geometry's thickness ratio, and their sweep of maximum thickness moves with the leading
    edge sweep (``sweep - le_sweep_deg`` of the buildup). Aspect ratio and leading-edge sweep go to the induced-drag
    factor ``k1`` (Raymer Eqs. 12.47 to 12.49). All other components are unchanged.
    """
    lifting = [c["name"] for c in b["components"] if c["form"] == "lifting"]
    names = g.get("wing_components") or [n for n in lifting if "wing" in n.lower()] or lifting[:1]
    missing = set(names) - set(lifting)
    if missing:
        raise ValueError(f"geometry.wing_components {sorted(missing)} are not lifting components of [aero_buildup]")
    comps = [
        {**c, "tc": g["thickness"], "sweep_max_t_deg": c["sweep_max_t_deg"] + (g["sweep"] - b["le_sweep_deg"])} if c["name"] in names else c
        for c in b["components"]
    ]
    return {**b, "components": comps, "aspect_ratio": g["aspect_ratio"], "le_sweep_deg": g["sweep"]}
