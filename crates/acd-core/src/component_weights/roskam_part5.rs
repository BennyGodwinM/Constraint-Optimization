//! Roskam, *Airplane Design Part V: Component Weight Estimation*, Chapter 5 (Class II structure
//! weights): wing (5.1), empennage (5.2), fuselage (5.3), nacelles (5.4), landing gear (5.5).
//! British units, results in pounds; angles in radians. Symbols follow the book's.
//!
//! Every equation was transcribed from the page images of the PDF (the OCR text has scrambled
//! exponents) and checked against the worked examples of section 4.3 (Selene twin propeller
//! airplane, Ourania jet transport, Eris fighter) where those print their inputs; the unit tests
//! reproduce the printed component weights.
//!
//! Implemented (book page in brackets): wing 5.2, 5.3 Cessna [67], 5.4 USAF, 5.5 Torenbeek light
//! [68], 5.6 GD, 5.7 Torenbeek transport [69], 5.9 and 5.10 GD fighter USAF/USN [70], with the
//! special notes of 5.1.2.2 [69-70]; tails 5.12 to 5.21 [71-74]; fuselage 5.22, 5.25 to 5.28
//! [75-77]; nacelles 5.30 to 5.37 [79-80]; landing gear 5.40 to 5.43 and Table 5.1 [81-82].
//!
//! Not implemented, because the page image is ambiguous or the book is inconsistent:
//! * 5.23 (Cessna low-wing fuselage): the printed equation ends in an unexplained `/100`, which
//!   would give a fuselage of about 1 lb.
//! * 5.24 (Cessna high-wing fuselage): uses a maximum perimeter `Pmax` the book never defines.
//! * 5.29 (Cessna nacelle): printed as `Wn = Kn WTO` with `Kn` in lb/hp, a units typo.
//! * 5.38, 5.39 (Cessna landing gear): the parenthesis of the main-gear term is lost in print.
//!
//! The Selene tables use `nult = 6.6` in the USAF and Torenbeek-light equations while the printed
//! input list says 5.16; the tests use the value that reproduces the tables.

#![allow(clippy::too_many_arguments)]

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

/// The three worked-example classes of section 4.3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    /// General aviation twin propeller airplane (Selene): Cessna/USAF/Torenbeek light methods.
    #[default]
    TwinPropeller,
    /// Commercial transport (Ourania): GD and Torenbeek methods.
    JetTransport,
    /// Fighter and attack (Eris): GD fighter methods.
    Fighter,
}

/// Engine installation for the nacelle weight (Torenbeek 5.31 to 5.37).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NacelleType {
    HorizontallyOpposedPiston,
    Radial,
    #[default]
    Turboprop,
    /// Turbojet or low bypass ratio turbofan (5.36).
    TurbojetLowBypass,
    /// High bypass ratio turbofan (5.37).
    HighBypassTurbofan,
}

/// Row of Table 5.1 (page 82) for the Torenbeek landing gear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GearType {
    /// Jet trainers and business jets, retractable.
    JetTrainerBusinessJet,
    /// Other civil airplanes, fixed gear (main, nose and tail wheel rows).
    CivilFixed,
    /// Other civil airplanes, retractable gear.
    #[default]
    CivilRetractable,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(default)]
pub struct Inputs {
    pub class: Class,
    /// US Navy equations (5.10, 5.28, 5.43) instead of the USAF ones, for the fighter class.
    pub navy: bool,
    /// Take-off weight (lb); for military airplanes the flight design gross weight.
    pub w_to: f64,
    /// Maximum zero fuel weight `WMZF = WTO - WF` (lb), for 5.7.
    pub w_mzf: f64,
    /// Design ultimate load factor `nult`.
    pub n_ult: f64,
    // Wing
    pub s: f64,
    pub aspect_ratio: f64,
    pub taper: f64,
    pub sweep_qc: f64,
    pub sweep_hc: f64,
    pub sweep_le: f64,
    /// Maximum thickness ratio `(t/c)m`.
    pub t_c_max: f64,
    pub span: f64,
    /// Wing root chord maximum thickness `tr` (ft).
    pub t_root: f64,
    /// Maximum level speed at sea level (kt) and Mach number.
    pub v_h: f64,
    pub m_h: f64,
    /// 1.0 fixed wing, 1.175 variable sweep (`Kw`, 5.9 and 5.10).
    pub k_w: f64,
    // Wing special notes (5.1.2.2)
    pub has_spoilers: bool,
    pub n_wing_engines: u32,
    pub gear_not_under_wing: bool,
    pub braced_wing: bool,
    pub fowler_flaps: bool,
    // Horizontal tail
    pub s_h: f64,
    pub a_h: f64,
    pub b_h: f64,
    pub t_root_h: f64,
    /// Wing `c/4` to tail `c/4` distance (ft) for horizontal and vertical tail.
    pub l_h: f64,
    pub l_v: f64,
    pub c_bar: f64,
    pub sweep_hc_h: f64,
    pub variable_incidence_stab: bool,
    // Vertical tail (areas and span per fin)
    pub n_vt: f64,
    pub s_v: f64,
    pub a_v: f64,
    pub b_v: f64,
    pub t_root_v: f64,
    pub sweep_qc_v: f64,
    pub sweep_hc_v: f64,
    pub taper_v: f64,
    /// Rudder area (ft2) and height of horizontal tail on the fin (ft; 0 for fuselage mounted).
    pub s_r: f64,
    pub z_h: f64,
    // Fuselage
    pub l_f: f64,
    pub w_f: f64,
    pub h_f: f64,
    /// Design cruise and dive speeds (KEAS), dive dynamic pressure (psf).
    pub v_c: f64,
    pub v_d: f64,
    pub q_d: f64,
    /// Fuselage gross shell area (ft2).
    pub s_fgs: f64,
    /// 1.25 for inlets in or on the fuselage, else 1.0 (`Kinl`).
    pub k_inl: f64,
    pub pressurized: bool,
    pub main_gear_on_fuselage: bool,
    pub cargo_floor: bool,
    /// Tail booms (fighter): count, length, `wf + hf` and shell area entered in 5.27 for each boom
    /// (the Eris example enters its printed 61.2 ft2 for each of the two booms).
    pub n_booms: f64,
    pub l_boom: f64,
    pub wh_boom: f64,
    pub s_fgs_boom: f64,
    // Nacelles
    pub nacelle_type: NacelleType,
    /// Total take-off power (hp) and total take-off thrust (lb).
    pub p_to: f64,
    pub t_to: f64,
    pub gear_retracts_into_nacelles: bool,
    pub exhaust_over_wing: bool,
    /// Turbine nacelle (5.34, 5.35): inlets, capture area each (ft2), length (ft), pressure (psi).
    pub n_inl: f64,
    pub a_inl: f64,
    pub l_n: f64,
    pub p_2: f64,
    // Landing gear
    pub gear_type: GearType,
    pub high_wing: bool,
    /// Design landing weight (lb), landing ultimate load factor, main/nose strut lengths (ft).
    pub w_l: f64,
    pub n_ult_l: f64,
    pub l_s_main: f64,
}

// ---------------------------------------------------------------- 5.1 wing

/// Eq. 5.2, Cessna cantilever wing.
pub fn wing_cessna_cantilever(w_to: f64, s: f64, n_ult: f64, a: f64) -> f64 {
    0.04674 * w_to.powf(0.397) * s.powf(0.360) * n_ult.powf(0.397) * a.powf(1.712)
}

/// Eq. 5.3, Cessna strut braced wing (does not use `WTO`).
pub fn wing_cessna_strut(s: f64, a: f64, n_ult: f64) -> f64 {
    0.002933 * s.powf(1.018) * a.powf(2.473) * n_ult.powf(0.611)
}

/// Eq. 5.4, USAF light and utility airplanes. `sweep_qc` in radians, `v_h` in kt.
pub fn wing_usaf(
    w_to: f64,
    n_ult: f64,
    a: f64,
    sweep_qc: f64,
    s: f64,
    taper: f64,
    t_c_m: f64,
    v_h: f64,
) -> f64 {
    96.948
        * ((w_to * n_ult / 1e5).powf(0.65)
            * (a / sweep_qc.cos()).powf(0.57)
            * (s / 100.0).powf(0.61)
            * ((1.0 + taper) / (2.0 * t_c_m)).powf(0.36)
            * (1.0 + v_h / 500.0).powf(0.5))
        .powf(0.993)
}

/// Eq. 5.5, Torenbeek light transports below 12,500 lb. `sweep_hc` is the semi-chord sweep.
pub fn wing_torenbeek_light(w_to: f64, b: f64, sweep_hc: f64, n_ult: f64, s: f64, t_r: f64) -> f64 {
    torenbeek_wing(0.00125, w_to, b, sweep_hc, n_ult, s, t_r)
}

/// Eq. 5.7, Torenbeek transports above 12,500 lb, with `WMZF` in place of `WTO`.
pub fn wing_torenbeek_transport(
    w_mzf: f64,
    b: f64,
    sweep_hc: f64,
    n_ult: f64,
    s: f64,
    t_r: f64,
) -> f64 {
    torenbeek_wing(0.0017, w_mzf, b, sweep_hc, n_ult, s, t_r)
}

fn torenbeek_wing(k: f64, w: f64, b: f64, sweep_hc: f64, n_ult: f64, s: f64, t_r: f64) -> f64 {
    let c = sweep_hc.cos();
    k * w
        * (b / c).powf(0.75)
        * (1.0 + (6.3 * c / b).sqrt())
        * n_ult.powf(0.55)
        * (b * s / (t_r * w * c)).powf(0.30)
}

/// Eq. 5.6, GD commercial transport wing. Valid for `MH` 0.4 to 0.8, `(t/c)m` 0.08 to 0.15, `A` 4 to 12.
pub fn wing_gd_transport(
    s: f64,
    a: f64,
    m_h: f64,
    w_to: f64,
    n_ult: f64,
    taper: f64,
    t_c_m: f64,
    sweep_hc: f64,
) -> f64 {
    0.00428 * s.powf(0.48) * a * m_h.powf(0.43) * (w_to * n_ult).powf(0.84) * taper.powf(0.14)
        / ((100.0 * t_c_m).powf(0.76) * sweep_hc.cos().powf(1.54))
}

fn fighter_sweep_term(sweep_le: f64, taper: f64, a: f64) -> f64 {
    (sweep_le.tan() - 2.0 * (1.0 - taper) / (a * (1.0 + taper))).powi(2) + 1.0
}

/// Eq. 5.9, GD wing for USAF fighter and attack airplanes. `k_w` 1.0 fixed, 1.175 variable sweep.
pub fn wing_gd_fighter_usaf(
    k_w: f64,
    n_ult: f64,
    w_to: f64,
    t_c_m: f64,
    sweep_le: f64,
    taper: f64,
    a: f64,
    s: f64,
) -> f64 {
    3.08 * ((k_w * n_ult * w_to / t_c_m) * fighter_sweep_term(sweep_le, taper, a) * 1e-6)
        .powf(0.593)
        * (a * (1.0 + taper)).powf(0.89)
        * s.powf(0.741)
}

/// Eq. 5.10, GD wing for USN fighter and attack airplanes.
pub fn wing_gd_fighter_usn(
    k_w: f64,
    n_ult: f64,
    w_to: f64,
    t_c_m: f64,
    sweep_le: f64,
    taper: f64,
    a: f64,
    s: f64,
) -> f64 {
    19.29
        * ((k_w * n_ult * w_to / t_c_m) * fighter_sweep_term(sweep_le, taper, a) * 1e-6).powf(0.464)
        * ((1.0 + taper) * a).powf(0.70)
        * s.powf(0.58)
}

/// Special notes 2 to 6 after Eqs. 5.6 and 5.7 (pages 69-70): spoilers and speed brakes +2 percent,
/// two wing engines -5 percent, four -10 percent, gear not under the wing -5 percent, braced wing
/// -30 percent (the book says the strut, about 10 percent of the wing, is then included). The Fowler
/// flap +2 percent of note 7 is a separate line in the buildup. Note 1: normal high lift devices
/// and ailerons are already in 5.6 and 5.7.
pub fn wing_notes_factor(i: &Inputs) -> f64 {
    let mut f = 1.0;
    if i.has_spoilers {
        f *= 1.02;
    }
    match i.n_wing_engines {
        2 => f *= 0.95,
        4 => f *= 0.90,
        _ => {}
    }
    if i.gear_not_under_wing {
        f *= 0.95;
    }
    if i.braced_wing {
        f *= 0.70;
    }
    f
}

// ------------------------------------------------------------ 5.2 empennage

/// Eq. 5.12, Cessna horizontal tail; `t_r_h` is the root thickness (ft). No sweep factor.
pub fn htail_cessna(w_to: f64, s_h: f64, a_h: f64, t_r_h: f64) -> f64 {
    3.184 * w_to.powf(0.887) * s_h.powf(0.101) * a_h.powf(0.138) / (57.5 * t_r_h.powf(0.223))
}

/// Eq. 5.13, Cessna vertical tail.
pub fn vtail_cessna(w_to: f64, s_v: f64, a_v: f64, t_r_v: f64, sweep_qc_v: f64) -> f64 {
    1.68 * w_to.powf(0.567) * s_v.powf(1.249) * a_v.powf(0.482)
        / (15.6 * t_r_v.powf(0.747) * sweep_qc_v.cos().powf(0.882))
}

/// Eq. 5.14, USAF horizontal tail; `l_h` in ft, `b_h` and `t_r_h` in ft.
pub fn htail_usaf(w_to: f64, n_ult: f64, s_h: f64, l_h: f64, b_h: f64, t_r_h: f64) -> f64 {
    127.0
        * ((w_to * n_ult / 1e5).powf(0.87)
            * (s_h / 100.0).powf(1.2)
            * 0.289
            * (l_h / 10.0).powf(0.483)
            * (b_h / t_r_h).powf(0.5))
        .powf(0.458)
}

/// Eq. 5.15, USAF vertical tail.
pub fn vtail_usaf(w_to: f64, n_ult: f64, s_v: f64, b_v: f64, t_r_v: f64) -> f64 {
    98.5 * ((w_to * n_ult / 1e5).powf(0.87)
        * (s_v / 100.0).powf(1.2)
        * 0.289
        * (b_v / t_r_v).powf(0.5))
    .powf(0.458)
}

/// Eq. 5.16, Torenbeek whole empennage of light transports (design dive speed up to 250 kt).
pub fn empennage_torenbeek_light(n_ult: f64, s_v: f64, s_h: f64) -> f64 {
    0.04 * (n_ult * (s_v + s_h).powi(2)).powf(0.75)
}

/// Eq. 5.17, GD horizontal tail. `c_bar` mean chord, `l_h` arm (ft).
pub fn htail_gd(
    w_to: f64,
    n_ult: f64,
    s_h: f64,
    b_h: f64,
    t_r_h: f64,
    c_bar: f64,
    l_h: f64,
) -> f64 {
    0.0034
        * ((w_to * n_ult).powf(0.813)
            * s_h.powf(0.584)
            * (b_h / t_r_h).powf(0.033)
            * (c_bar / l_h).powf(0.28))
        .powf(0.915)
}

/// Eq. 5.18, GD vertical tail. `z_h` is 0 for a fuselage mounted horizontal tail.
pub fn vtail_gd(
    w_to: f64,
    n_ult: f64,
    z_h: f64,
    b_v: f64,
    s_v: f64,
    m_h: f64,
    l_v: f64,
    s_r: f64,
    a_v: f64,
    taper_v: f64,
    sweep_qc_v: f64,
) -> f64 {
    0.19 * ((1.0 + z_h / b_v).powf(0.5)
        * (w_to * n_ult).powf(0.363)
        * s_v.powf(1.089)
        * m_h.powf(0.601)
        * l_v.powf(-0.726)
        * (1.0 + s_r / s_v).powf(0.217)
        * a_v.powf(0.337)
        * (1.0 + taper_v).powf(0.363)
        * sweep_qc_v.cos().powf(-0.484))
    .powf(1.014)
}

fn torenbeek_tail(k: f64, s: f64, v_d: f64, sweep_hc: f64) -> f64 {
    k * s * (3.81 * (s.powf(0.2) * v_d) / (1000.0 * sweep_hc.cos().sqrt()) - 0.287)
}

/// Eq. 5.19, Torenbeek horizontal tail; `k_h` 1.0 fixed, 1.1 variable incidence; `v_d` in KEAS.
pub fn htail_torenbeek(k_h: f64, s_h: f64, v_d: f64, sweep_hc_h: f64) -> f64 {
    torenbeek_tail(k_h, s_h, v_d, sweep_hc_h)
}

/// Eq. 5.21: `Kv = 1 + 0.15 (Sh zh / (Sv bv))` for fin mounted tails, 1.0 for fuselage mounted.
pub fn k_v_fin(s_h: f64, z_h: f64, s_v: f64, b_v: f64) -> f64 {
    1.0 + 0.15 * (s_h * z_h / (s_v * b_v))
}

/// Eq. 5.20, Torenbeek vertical tail, `k_v` from [`k_v_fin`].
pub fn vtail_torenbeek(k_v: f64, s_v: f64, v_d: f64, sweep_hc_v: f64) -> f64 {
    torenbeek_tail(k_v, s_v, v_d, sweep_hc_v)
}

// ------------------------------------------------------------- 5.3 fuselage

/// Eq. 5.22, flying boat and amphibian: 1.65 times the land-based fuselage.
pub fn fuselage_flying_boat(w_f: f64) -> f64 {
    1.65 * w_f
}

/// Eq. 5.25, USAF light and utility fuselage; `w_f`, `h_f`, `l_f` in ft, `v_c` in KEAS.
pub fn fuselage_usaf(w_to: f64, n_ult: f64, l_f: f64, w_f: f64, h_f: f64, v_c: f64) -> f64 {
    200.0
        * ((w_to * n_ult / 1e5).powf(0.286)
            * (l_f / 10.0).powf(0.857)
            * ((w_f + h_f) / 10.0)
            * (v_c / 100.0).powf(0.338))
        .powf(1.1)
}

/// Eq. 5.26, GD fuselage (transports and USAF military). The book's leading factor 2 is included;
/// for fighters it says to leave it off (section 5.3.4), see [`fuselage_gd_fighter`].
pub fn fuselage_gd(k_inl: f64, q_d: f64, w_to: f64, l_f: f64, h_f: f64) -> f64 {
    2.0 * fuselage_gd_fighter(k_inl, q_d, w_to, l_f, h_f)
}

/// Eq. 5.26 without the factor 2, as prescribed for fighters (page 78).
pub fn fuselage_gd_fighter(k_inl: f64, q_d: f64, w_to: f64, l_f: f64, h_f: f64) -> f64 {
    10.43
        * k_inl.powf(1.42)
        * (q_d / 100.0).powf(0.283)
        * (w_to / 1000.0).powf(0.95)
        * (l_f / h_f).powf(0.71)
}

/// Eq. 5.27, Torenbeek fuselage. `k_f` is the product of 1.08 (pressurized), 1.07 (main gear on the
/// fuselage), 1.10 (cargo floor). Also used per tail boom with `k_f = 1`.
pub fn fuselage_torenbeek(k_f: f64, v_d: f64, l_h: f64, w_plus_h: f64, s_fgs: f64) -> f64 {
    0.021 * k_f * ((v_d * l_h) / w_plus_h).sqrt() * s_fgs.powf(1.2)
}

/// Eq. 5.28, GD fuselage for USN airplanes; `q_l` is the book's `qL` (design dive dynamic pressure).
pub fn fuselage_gd_usn(k_inl: f64, q_l: f64, w_to: f64, l_f: f64, h_f: f64) -> f64 {
    11.03
        * k_inl.powf(1.23)
        * (q_l / 100.0).powf(0.245)
        * (w_to / 1000.0).powf(0.98)
        * (l_f / h_f).powf(0.61)
}

// -------------------------------------------------------------- 5.4 nacelles

/// Eq. 5.30, Torenbeek single engine propeller airplane, nacelle in the fuselage nose.
pub fn nacelle_single_prop(p_to: f64) -> f64 {
    2.5 * p_to.sqrt()
}

/// Eqs. 5.31 to 5.33, multi-engine piston or turboprop nacelles (total take-off power in hp, all
/// nacelles), plus the two notes: gear retracting into the nacelles +0.04 lb/hp, exhaust over the
/// wing +0.11 lb/hp.
pub fn nacelle_torenbeek_prop(
    kind: NacelleType,
    p_to: f64,
    gear_in_nacelles: bool,
    exhaust_over_wing: bool,
) -> f64 {
    let base = match kind {
        NacelleType::HorizontallyOpposedPiston => 0.32 * p_to,
        NacelleType::Radial => 0.045 * p_to.powf(1.25),
        _ => 0.14 * p_to,
    };
    base + if gear_in_nacelles { 0.04 * p_to } else { 0.0 }
        + if exhaust_over_wing { 0.11 * p_to } else { 0.0 }
}

/// Eq. 5.34, GD nacelle for turbojets (all inlets).
pub fn nacelle_gd_turbojet(n_inl: f64, a_inl: f64, l_n: f64, p_2: f64) -> f64 {
    3.0 * n_inl * (a_inl.sqrt() * l_n * p_2).powf(0.731)
}

/// Eq. 5.35, GD nacelle for turbofans.
pub fn nacelle_gd_turbofan(n_inl: f64, a_inl: f64, l_n: f64, p_2: f64) -> f64 {
    7.435 * n_inl * (a_inl.sqrt() * l_n * p_2).powf(0.731)
}

/// Eqs. 5.36 and 5.37, Torenbeek nacelles from total take-off thrust (lb); `high_bypass` selects 0.065.
pub fn nacelle_torenbeek_jet(t_to: f64, high_bypass: bool) -> f64 {
    (if high_bypass { 0.065 } else { 0.055 }) * t_to
}

// ---------------------------------------------------------- 5.5 landing gear

/// Eq. 5.40, USAF landing gear including the nose gear; `l_s_main` main strut length (ft).
pub fn gear_usaf(l_s_main: f64, w_l: f64, n_ult_l: f64) -> f64 {
    0.054 * l_s_main.powf(0.501) * (w_l * n_ult_l).powf(0.684)
}

/// Eq. 5.41, GD landing gear.
pub fn gear_gd(w_to: f64) -> f64 {
    62.61 * (w_to / 1000.0).powf(0.84)
}

/// Eq. 5.43, GD landing gear for USN military airplanes.
pub fn gear_gd_usn(w_to: f64) -> f64 {
    129.1 * (w_to / 1000.0).powf(0.66)
}

/// Table 5.1 constants `(Ag, Bg, Cg, Dg)` for (main, nose, tail); tail is `None` where not listed.
type GearRow = (f64, f64, f64, f64);
pub fn gear_constants(kind: GearType) -> (GearRow, GearRow, Option<GearRow>) {
    match kind {
        GearType::JetTrainerBusinessJet => ((33.0, 0.04, 0.021, 0.0), (12.0, 0.06, 0.0, 0.0), None),
        GearType::CivilFixed => (
            (20.0, 0.10, 0.019, 0.0),
            (25.0, 0.0, 0.0024, 0.0),
            Some((9.0, 0.0, 0.0024, 0.0)),
        ),
        GearType::CivilRetractable => (
            (40.0, 0.16, 0.019, 1.5e-5),
            (20.0, 0.10, 0.0, 2.0e-6),
            Some((5.0, 0.0, 0.0031, 0.0)),
        ),
    }
}

/// Eq. 5.42 for one gear leg with the Table 5.1 constants `(Ag, Bg, Cg, Dg)`.
pub fn gear_torenbeek_leg(k_gr: f64, w_to: f64, (a, b, c, d): GearRow) -> f64 {
    k_gr * (a + b * w_to.powf(0.75) + c * w_to + d * w_to.powf(1.5))
}

/// Eq. 5.42 `(main, nose)` weights; `k_gr` is 1.0 for low wing and 1.08 for high wing airplanes.
pub fn gear_torenbeek(kind: GearType, high_wing: bool, w_to: f64) -> (f64, f64) {
    let (main, nose, _) = gear_constants(kind);
    let k = if high_wing { 1.08 } else { 1.0 };
    (
        gear_torenbeek_leg(k, w_to, main),
        gear_torenbeek_leg(k, w_to, nose),
    )
}

// ------------------------------------------------------------------ buildups

fn mean(a: f64, b: f64) -> f64 {
    0.5 * (a + b)
}

/// Assembles the structure buildup for `i.class`. Where the book gives two methods for a component
/// the line is their mean; the book's own "use as Class II" column weighs them by judgement.
pub fn estimate(i: &Inputs) -> Buildup {
    match i.class {
        Class::TwinPropeller => estimate_twin_propeller(i),
        Class::JetTransport => estimate_jet_transport(i),
        Class::Fighter => estimate_fighter(i),
    }
}

fn estimate_twin_propeller(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Roskam Part V twin propeller airplane (Eqs. 5.4-5.5, 5.14-5.16, 5.25, 5.27, 5.31-5.33, 5.40, 5.42)");
    let wing = mean(
        wing_usaf(
            i.w_to,
            i.n_ult,
            i.aspect_ratio,
            i.sweep_qc,
            i.s,
            i.taper,
            i.t_c_max,
            i.v_h,
        ),
        wing_torenbeek_light(i.w_to, i.span, i.sweep_hc, i.n_ult, i.s, i.t_root),
    );
    b.push(
        "Wing",
        Group::Structure,
        wing,
        "Roskam Eq. 5.4 (USAF) and 5.5 (Torenbeek), mean",
    );
    if i.fowler_flaps {
        b.push(
            "Wing Fowler flap adjustment",
            Group::Structure,
            0.02 * wing,
            "Roskam note 7, page 70 (2 percent)",
        );
    }
    let usaf_emp = htail_usaf(i.w_to, i.n_ult, i.s_h, i.l_h, i.b_h, i.t_root_h)
        + vtail_usaf(i.w_to, i.n_ult, i.s_v, i.b_v, i.t_root_v);
    let emp = mean(usaf_emp, empennage_torenbeek_light(i.n_ult, i.s_v, i.s_h));
    b.push(
        "Empennage",
        Group::Structure,
        emp,
        "Roskam Eqs. 5.14 + 5.15 (USAF) and 5.16 (Torenbeek), mean",
    );
    let k_f = if i.pressurized { 1.08 } else { 1.0 }
        * if i.main_gear_on_fuselage { 1.07 } else { 1.0 }
        * if i.cargo_floor { 1.10 } else { 1.0 };
    let fus = mean(
        fuselage_usaf(i.w_to, i.n_ult, i.l_f, i.w_f, i.h_f, i.v_c),
        fuselage_torenbeek(k_f, i.v_d, i.l_h, i.w_f + i.h_f, i.s_fgs),
    );
    b.push(
        "Fuselage",
        Group::Structure,
        fus,
        "Roskam Eqs. 5.25 (USAF) and 5.27 (Torenbeek), mean",
    );
    let nac = nacelle_torenbeek_prop(
        i.nacelle_type,
        i.p_to,
        i.gear_retracts_into_nacelles,
        i.exhaust_over_wing,
    );
    b.push(
        "Nacelles",
        Group::Structure,
        nac,
        "Roskam Eqs. 5.31-5.33 (Torenbeek, all nacelles)",
    );
    let (main, nose) = gear_torenbeek(i.gear_type, i.high_wing, i.w_to);
    let gear = mean(gear_usaf(i.l_s_main, i.w_l, i.n_ult_l), main + nose);
    b.push(
        "Landing gear",
        Group::Structure,
        gear,
        "Roskam Eqs. 5.40 (USAF) and 5.42 (Torenbeek), mean",
    );
    b
}

fn estimate_jet_transport(i: &Inputs) -> Buildup {
    let mut b = Buildup::new(
        "Roskam Part V jet transport (Eqs. 5.6-5.7, 5.17-5.20, 5.26-5.27, 5.35-5.37, 5.41-5.42)",
    );
    let wing = wing_notes_factor(i)
        * mean(
            wing_gd_transport(
                i.s,
                i.aspect_ratio,
                i.m_h,
                i.w_to,
                i.n_ult,
                i.taper,
                i.t_c_max,
                i.sweep_hc,
            ),
            wing_torenbeek_transport(i.w_mzf, i.span, i.sweep_hc, i.n_ult, i.s, i.t_root),
        );
    b.push(
        "Wing",
        Group::Structure,
        wing,
        "Roskam Eqs. 5.6 (GD) and 5.7 (Torenbeek), mean, with special notes 2-6",
    );
    if i.fowler_flaps {
        b.push(
            "Wing Fowler flap adjustment",
            Group::Structure,
            0.02 * wing,
            "Roskam note 7, page 70 (2 percent)",
        );
    }
    let k_h = if i.variable_incidence_stab { 1.1 } else { 1.0 };
    let ht = mean(
        htail_gd(i.w_to, i.n_ult, i.s_h, i.b_h, i.t_root_h, i.c_bar, i.l_h),
        htail_torenbeek(k_h, i.s_h, i.v_d, i.sweep_hc_h),
    );
    b.push(
        "Horizontal tail",
        Group::Structure,
        ht,
        "Roskam Eqs. 5.17 (GD) and 5.19 (Torenbeek), mean",
    );
    let k_v = k_v_fin(i.s_h, i.z_h, i.s_v, i.b_v);
    let vt = mean(
        vtail_gd(
            i.w_to,
            i.n_ult,
            i.z_h,
            i.b_v,
            i.s_v,
            i.m_h,
            i.l_v,
            i.s_r,
            i.a_v,
            i.taper_v,
            i.sweep_qc_v,
        ),
        vtail_torenbeek(k_v, i.s_v, i.v_d, i.sweep_hc_v),
    );
    b.push(
        "Vertical tail",
        Group::Structure,
        vt,
        "Roskam Eqs. 5.18 (GD) and 5.20 (Torenbeek), mean",
    );
    let k_f = if i.pressurized { 1.08 } else { 1.0 }
        * if i.main_gear_on_fuselage { 1.07 } else { 1.0 }
        * if i.cargo_floor { 1.10 } else { 1.0 };
    let fus = mean(
        fuselage_gd(i.k_inl, i.q_d, i.w_to, i.l_f, i.h_f),
        fuselage_torenbeek(k_f, i.v_d, i.l_h, i.w_f + i.h_f, i.s_fgs),
    );
    b.push(
        "Fuselage",
        Group::Structure,
        fus,
        "Roskam Eqs. 5.26 (GD) and 5.27 (Torenbeek), mean",
    );
    let high_bypass = i.nacelle_type == NacelleType::HighBypassTurbofan;
    let gd_nac = if high_bypass {
        nacelle_gd_turbofan(i.n_inl, i.a_inl, i.l_n, i.p_2)
    } else {
        nacelle_gd_turbojet(i.n_inl, i.a_inl, i.l_n, i.p_2)
    };
    let nac = mean(gd_nac, nacelle_torenbeek_jet(i.t_to, high_bypass));
    b.push(
        "Nacelles",
        Group::Structure,
        nac,
        "Roskam Eqs. 5.34/5.35 (GD) and 5.36/5.37 (Torenbeek), mean",
    );
    let (main, nose) = gear_torenbeek(i.gear_type, i.high_wing, i.w_to);
    b.push(
        "Landing gear",
        Group::Structure,
        mean(gear_gd(i.w_to), main + nose),
        "Roskam Eqs. 5.41 (GD) and 5.42 (Torenbeek), mean",
    );
    b
}

fn estimate_fighter(i: &Inputs) -> Buildup {
    let mut b = Buildup::new(
        "Roskam Part V fighter/attack (Eqs. 5.9-5.10, 5.17-5.18, 5.26-5.28, 5.41-5.43)",
    );
    let wing_fn = if i.navy {
        wing_gd_fighter_usn
    } else {
        wing_gd_fighter_usaf
    };
    let wing = wing_fn(
        i.k_w,
        i.n_ult,
        i.w_to,
        i.t_c_max,
        i.sweep_le,
        i.taper,
        i.aspect_ratio,
        i.s,
    );
    b.push(
        "Wing",
        Group::Structure,
        wing,
        if i.navy {
            "Roskam Eq. 5.10"
        } else {
            "Roskam Eq. 5.9"
        },
    );
    if i.fowler_flaps {
        b.push(
            "Wing Fowler flap adjustment",
            Group::Structure,
            0.02 * wing,
            "Roskam note 7, page 70 (2 percent)",
        );
    }
    let n_vt = if i.n_vt > 0.0 { i.n_vt } else { 1.0 };
    b.push(
        "Horizontal tail",
        Group::Structure,
        htail_gd(i.w_to, i.n_ult, i.s_h, i.b_h, i.t_root_h, i.c_bar, i.l_h),
        "Roskam Eq. 5.17",
    );
    let vt = n_vt
        * vtail_gd(
            i.w_to,
            i.n_ult,
            i.z_h,
            i.b_v,
            i.s_v,
            i.m_h,
            i.l_v,
            i.s_r,
            i.a_v,
            i.taper_v,
            i.sweep_qc_v,
        );
    b.push(
        "Vertical tail",
        Group::Structure,
        vt,
        "Roskam Eq. 5.18 (per fin, times number of fins)",
    );
    let fus = if i.navy {
        fuselage_gd_usn(i.k_inl, i.q_d, i.w_to, i.l_f, i.h_f)
    } else {
        fuselage_gd_fighter(i.k_inl, i.q_d, i.w_to, i.l_f, i.h_f)
    };
    b.push(
        "Fuselage",
        Group::Structure,
        fus,
        if i.navy {
            "Roskam Eq. 5.28"
        } else {
            "Roskam Eq. 5.26 without the factor 2 (section 5.3.4)"
        },
    );
    if i.n_booms > 0.0 {
        let boom = i.n_booms * fuselage_torenbeek(1.0, i.v_d, i.l_boom, i.wh_boom, i.s_fgs_boom);
        b.push(
            "Tail booms",
            Group::Structure,
            boom,
            "Roskam Eq. 5.27 per boom with Kf = 1 (section 5.3)",
        );
    }
    if i.n_inl > 0.0 {
        let nac = if i.nacelle_type == NacelleType::HighBypassTurbofan {
            nacelle_gd_turbofan(i.n_inl, i.a_inl, i.l_n, i.p_2)
        } else {
            nacelle_gd_turbojet(i.n_inl, i.a_inl, i.l_n, i.p_2)
        };
        b.push(
            "Nacelles",
            Group::Structure,
            nac,
            "Roskam Eqs. 5.34/5.35 (section 5.4.4)",
        );
    }
    if i.navy {
        b.push(
            "Landing gear",
            Group::Structure,
            gear_gd_usn(i.w_to),
            "Roskam Eq. 5.43",
        );
    } else {
        let (main, nose) = gear_torenbeek(i.gear_type, i.high_wing, i.w_to);
        b.push(
            "Landing gear",
            Group::Structure,
            mean(gear_gd(i.w_to), main + nose),
            "Roskam Eqs. 5.41 (GD) and 5.42 (Torenbeek), mean",
        );
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn deg(x: f64) -> f64 {
        x * PI / 180.0
    }

    /// Relative agreement with a printed table value (the book rounds and its inputs are rounded).
    fn close(got: f64, want: f64, tol: f64) {
        assert!((got - want).abs() <= tol * want, "got {got}, book {want}");
    }

    // ---- Selene (section 4.3.1, Table 4.1a); the tables use nult = 6.6, see the module doc.
    #[test]
    fn selene_wing_usaf_580() {
        close(
            wing_usaf(7900.0, 6.6, 8.0, 0.0, 172.0, 0.4, 0.17, 248.0),
            580.0,
            0.01,
        );
    }

    #[test]
    fn selene_empennage() {
        let n = 6.6;
        let sum =
            htail_usaf(7900.0, n, 58.0, 24.3, 14.9, 0.53) + vtail_usaf(7900.0, n, 38.0, 6.16, 0.66);
        close(sum, 149.0, 0.01);
        close(empennage_torenbeek_light(n, 38.0, 58.0), 155.0, 0.01);
    }

    #[test]
    fn selene_fuselage_usaf_830() {
        close(
            fuselage_usaf(7900.0, 6.6, 39.3, 4.5, 5.5, 248.0),
            830.0,
            0.01,
        );
    }

    #[test]
    fn selene_gear_usaf_196() {
        // The book takes nult.l = 5.7 for the USAF gear (note 2, page 81).
        close(gear_usaf(6.0, 7505.0, 5.7), 196.0, 0.01);
    }

    // ---- Ourania (section 4.3.2, Table 4.2a)
    #[test]
    fn ourania_wing() {
        close(
            wing_gd_transport(1296.0, 10.0, 0.85, 127_000.0, 3.75, 0.32, 0.13, deg(33.5)),
            11_753.0,
            0.001,
        );
        close(
            wing_torenbeek_transport(127_000.0 - 25_850.0, 113.8, deg(33.5), 3.75, 1296.0, 2.26),
            15_973.0,
            0.001,
        );
    }

    #[test]
    fn ourania_tails() {
        close(
            htail_gd(127_000.0, 3.75, 254.0, 35.6, 1.30, 12.5, 32.5),
            949.0,
            0.001,
        );
        close(
            vtail_gd(
                127_000.0,
                3.75,
                0.0,
                1.0,
                200.0,
                0.85,
                35.8,
                90.0,
                1.8,
                0.32,
                deg(45.0),
            ),
            920.0,
            0.001,
        );
        close(htail_torenbeek(1.1, 254.0, 369.0, deg(33.5)), 1218.0, 0.005);
        close(vtail_torenbeek(1.0, 200.0, 369.0, deg(33.5)), 829.0, 0.005);
    }

    #[test]
    fn ourania_fuselage_nacelle_gear() {
        // lf/hf uses df = 13.2 ft; the equation's factor 2 is in the printed 15,748.
        close(
            fuselage_gd(1.0, 461.0, 127_000.0, 124.3, 13.2),
            15_748.0,
            0.001,
        );
        close(nacelle_gd_turbofan(2.0, 28.3, 11.7, 20.0), 2722.0, 0.001);
        close(gear_gd(127_000.0), 3663.0, 0.001);
        let (main, nose) = gear_torenbeek(GearType::CivilRetractable, false, 127_000.0);
        close(main, 4208.0, 0.001);
        close(nose, 783.0, 0.001);
    }

    // ---- Eris (section 4.3.3, Table 4.3a)
    #[test]
    fn eris_wing_and_tails() {
        close(
            wing_gd_fighter_usaf(1.0, 11.0, 61_660.0, 0.10, deg(3.5), 0.5, 6.0, 787.0),
            9490.0,
            0.001,
        );
        close(
            htail_gd(61_660.0, 11.0, 93.0, 18.3, 0.51, 11.9, 32.3),
            720.0,
            0.001,
        );
        // Sv = 147 ft2 is for both fins.
        close(
            2.0 * vtail_gd(
                61_660.0,
                11.0,
                6.0,
                6.0,
                73.5,
                0.68,
                26.0,
                0.22 * 73.5,
                1.2,
                0.55,
                deg(41.0),
            ),
            938.0,
            0.001,
        );
    }

    #[test]
    fn eris_fuselage_booms_gear() {
        close(
            fuselage_gd_fighter(1.25, 1072.0, 61_660.0, 41.3, 6.83),
            5044.0,
            0.001,
        );
        // Two booms, 33.3 ft long, wf + hf = 3.06 ft; the book's 458 lb uses the printed
        // Sfgs = 2 x 30.6 = 61.2 ft2 in the equation for each boom.
        close(
            2.0 * fuselage_torenbeek(1.0, 563.0, 33.3, 3.06, 61.2),
            458.0,
            0.002,
        );
        close(gear_gd(61_660.0), 1996.0, 0.001);
        let (main, nose) = gear_torenbeek(GearType::JetTrainerBusinessJet, true, 61_660.0);
        close(main, 1603.0, 0.001);
        close(nose, 267.0, 0.003);
    }

    // ---- Hand calculations for equations the examples do not exercise
    #[test]
    fn cessna_wing_hand_calculation() {
        let want = 0.04674
            * 2500f64.powf(0.397)
            * 170f64.powf(0.360)
            * 5.7f64.powf(0.397)
            * 7.5f64.powf(1.712);
        assert!((wing_cessna_cantilever(2500.0, 170.0, 5.7, 7.5) - want).abs() < 1e-9);
        let want = 0.002933 * 170f64.powf(1.018) * 7.5f64.powf(2.473) * 5.7f64.powf(0.611);
        assert!((wing_cessna_strut(170.0, 7.5, 5.7) - want).abs() < 1e-9);
    }

    #[test]
    fn cessna_tails_hand_calculation() {
        let h = 3.184 * 2500f64.powf(0.887) * 30f64.powf(0.101) * 4f64.powf(0.138)
            / (57.5 * 0.3f64.powf(0.223));
        assert!((htail_cessna(2500.0, 30.0, 4.0, 0.3) - h).abs() < 1e-9);
        let v = 1.68 * 2500f64.powf(0.567) * 20f64.powf(1.249) * 1.5f64.powf(0.482)
            / (15.6 * 0.3f64.powf(0.747) * deg(30.0).cos().powf(0.882));
        assert!((vtail_cessna(2500.0, 20.0, 1.5, 0.3, deg(30.0)) - v).abs() < 1e-9);
    }

    #[test]
    fn navy_wing_hand_calculation() {
        let t = (deg(35.0).tan() - 2.0 * 0.7 / (4.0 * 1.3)).powi(2) + 1.0;
        let want = 19.29
            * ((1.175 * 8.0 * 30_000.0 / 0.06) * t * 1e-6).powf(0.464)
            * (1.3f64 * 4.0).powf(0.70)
            * 400f64.powf(0.58);
        assert!(
            (wing_gd_fighter_usn(1.175, 8.0, 30_000.0, 0.06, deg(35.0), 0.3, 4.0, 400.0) - want)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn nacelle_notes_and_navy_items() {
        // 0.14 hp coefficient plus 0.04 gear and 0.11 exhaust notes.
        let n = nacelle_torenbeek_prop(NacelleType::Turboprop, 1000.0, true, true);
        assert!((n - 290.0).abs() < 1e-9);
        assert!(
            (nacelle_torenbeek_prop(NacelleType::HorizontallyOpposedPiston, 500.0, false, false)
                - 160.0)
                .abs()
                < 1e-9
        );
        assert!(
            (nacelle_torenbeek_prop(NacelleType::Radial, 1000.0, false, false)
                - 0.045 * 1000f64.powf(1.25))
            .abs()
                < 1e-9
        );
        assert!((nacelle_single_prop(400.0) - 50.0).abs() < 1e-9);
        assert!((nacelle_torenbeek_jet(40_000.0, false) - 2200.0).abs() < 1e-9);
        assert!((gear_gd_usn(40_000.0) - 129.1 * 40f64.powf(0.66)).abs() < 1e-9);
        assert!((fuselage_flying_boat(100.0) - 165.0).abs() < 1e-12);
        let want =
            11.03 * 1.25f64.powf(1.23) * 8f64.powf(0.245) * 30f64.powf(0.98) * 7f64.powf(0.61);
        assert!((fuselage_gd_usn(1.25, 800.0, 30_000.0, 56.0, 8.0) - want).abs() < 1e-9);
    }

    #[test]
    fn wing_special_notes() {
        let mut i = Inputs {
            n_wing_engines: 2,
            gear_not_under_wing: true,
            has_spoilers: true,
            ..Default::default()
        };
        assert!((wing_notes_factor(&i) - 1.02 * 0.95 * 0.95).abs() < 1e-12);
        i.n_wing_engines = 4;
        i.braced_wing = true;
        assert!((wing_notes_factor(&i) - 1.02 * 0.90 * 0.95 * 0.70).abs() < 1e-12);
    }

    #[test]
    fn gear_table_5_1_rows() {
        let (main, nose) = gear_torenbeek(GearType::CivilFixed, false, 4000.0);
        assert!((main - (20.0 + 0.10 * 4000f64.powf(0.75) + 0.019 * 4000.0)).abs() < 1e-9);
        assert!((nose - (25.0 + 0.0024 * 4000.0)).abs() < 1e-9);
        assert!(gear_constants(GearType::CivilFixed).2.is_some());
        assert!(gear_constants(GearType::JetTrainerBusinessJet).2.is_none());
    }

    fn ourania() -> Inputs {
        Inputs {
            class: Class::JetTransport,
            w_to: 127_000.0,
            w_mzf: 101_150.0,
            n_ult: 3.75,
            s: 1296.0,
            aspect_ratio: 10.0,
            taper: 0.32,
            sweep_hc: deg(33.5),
            t_c_max: 0.13,
            span: 113.8,
            t_root: 2.26,
            m_h: 0.85,
            fowler_flaps: true,
            s_h: 254.0,
            b_h: 35.6,
            t_root_h: 1.30,
            c_bar: 12.5,
            l_h: 32.5,
            sweep_hc_h: deg(33.5),
            variable_incidence_stab: true,
            s_v: 200.0,
            b_v: 1.0,
            l_v: 35.8,
            s_r: 90.0,
            a_v: 1.8,
            taper_v: 0.32,
            sweep_qc_v: deg(45.0),
            sweep_hc_v: deg(33.5),
            l_f: 124.3,
            w_f: 13.2,
            h_f: 13.2,
            v_d: 369.0,
            q_d: 461.0,
            k_inl: 1.0,
            s_fgs: 5000.0,
            pressurized: true,
            nacelle_type: NacelleType::HighBypassTurbofan,
            t_to: 48_000.0,
            n_inl: 2.0,
            a_inl: 28.3,
            l_n: 11.7,
            p_2: 20.0,
            gear_type: GearType::CivilRetractable,
            ..Default::default()
        }
    }

    #[test]
    fn jet_transport_buildup_is_assembled() {
        let b = estimate(&ourania());
        let wing = b.get("Wing").unwrap();
        // Mean of the two printed methods, 11,753 and 15,973.
        close(wing, 13_863.0, 0.002);
        close(
            b.get("Wing Fowler flap adjustment").unwrap(),
            0.02 * wing,
            1e-12,
        );
        close(
            b.get("Landing gear").unwrap(),
            0.5 * (3663.0 + 783.0 + 4208.0),
            0.002,
        );
        assert_eq!(b.components.len(), 7);
        assert!(b.total_lb() > 30_000.0);
    }

    #[test]
    fn fighter_and_twin_prop_buildups() {
        let eris = Inputs {
            class: Class::Fighter,
            w_to: 61_660.0,
            n_ult: 11.0,
            s: 787.0,
            aspect_ratio: 6.0,
            taper: 0.5,
            k_w: 1.0,
            sweep_le: deg(3.5),
            t_c_max: 0.10,
            s_h: 93.0,
            b_h: 18.3,
            t_root_h: 0.51,
            c_bar: 11.9,
            l_h: 32.3,
            n_vt: 2.0,
            s_v: 73.5,
            b_v: 6.0,
            z_h: 6.0,
            m_h: 0.68,
            l_v: 26.0,
            s_r: 0.22 * 73.5,
            a_v: 1.2,
            taper_v: 0.55,
            sweep_qc_v: deg(41.0),
            l_f: 41.3,
            h_f: 6.83,
            q_d: 1072.0,
            v_d: 563.0,
            k_inl: 1.25,
            n_booms: 2.0,
            l_boom: 33.3,
            wh_boom: 3.06,
            s_fgs_boom: 61.2,
            gear_type: GearType::JetTrainerBusinessJet,
            high_wing: true,
            ..Default::default()
        };
        let b = estimate(&eris);
        close(b.get("Wing").unwrap(), 9490.0, 0.001);
        close(b.get("Tail booms").unwrap(), 458.0, 0.002);
        assert!(b.get("Nacelles").is_none());

        let selene = Inputs {
            class: Class::TwinPropeller,
            w_to: 7900.0,
            n_ult: 6.6,
            s: 172.0,
            aspect_ratio: 8.0,
            taper: 0.4,
            t_c_max: 0.17,
            v_h: 248.0,
            span: 37.1,
            t_root: 1.13,
            s_h: 58.0,
            b_h: 14.9,
            t_root_h: 0.53,
            l_h: 24.3,
            s_v: 38.0,
            b_v: 6.16,
            t_root_v: 0.66,
            l_f: 39.3,
            w_f: 4.5,
            h_f: 5.5,
            v_c: 248.0,
            v_d: 310.0,
            s_fgs: 700.0,
            pressurized: true,
            p_to: 1700.0,
            w_l: 7505.0,
            n_ult_l: 5.7,
            l_s_main: 6.0,
            fowler_flaps: true,
            ..Default::default()
        };
        let b = estimate(&selene);
        let wing = b.get("Wing").unwrap();
        close(
            wing,
            0.5 * (580.0 + 467.0 * (6.6f64 / 5.16).powf(0.55)),
            0.01,
        );
        close(
            b.get("Wing Fowler flap adjustment").unwrap(),
            0.02 * wing,
            1e-12,
        );
        close(b.get("Nacelles").unwrap(), 0.14 * 1700.0, 1e-12);
    }
}
