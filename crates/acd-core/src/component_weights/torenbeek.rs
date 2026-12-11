//! Torenbeek jet transport empty weight, *Advanced Aircraft Design* (Wiley, 2013), chapter 8
//! "Weight Engineering" (the "Theory of Optimum Weight" pages), section 8.3 (book pp. 234 to 239)
//! with the closed-form power plant and fuel relations of section 8.5 (pp. 243 to 247).
//!
//! **Units.** The book works in SI (N, m, m2, with some lbf equivalents in brackets). [`Inputs`] is
//! therefore SI: weights and thrust in newtons, lengths in metres, areas in m2, angles in radians.
//! [`estimate`] converts every component at the boundary with [`n_to_lb`] so the [`Buildup`] stays in
//! pounds like the other modules.
//!
//! Implemented (equation numbers as printed, each checked against the rendered page):
//! * 8.1 wing (primary plus secondary structure), 8.3 fuselage, 8.4 or 8.5 empennage (select with
//!   [`Tail`]), 8.6 or 8.7 landing gear (8.6 when the landing weight is given, else 8.7), 8.8 power
//!   plant with pylons, 8.9 airframe systems, 8.10 furnishings and equipment, operator's items
//!   (N per seat, typical values listed on p. 239).
//! * Section 8.5 closed forms as free functions: 8.24/8.26 sea level thrust from cruise drag,
//!   8.25 installed lapse, 8.27 power plant weight from cruise thrust, 8.28 installed efficiency, 8.29
//!   equivalent range, 8.30 mission fuel fraction, 8.32 propulsion function, 8.31 propulsion weight
//!   fraction.
//!
//! Left out on purpose:
//! * 8.2 (wing weight *fraction*) is a re-expression of 8.1 with the book's baseline constants
//!   ($\Omega_W$ = 30 N/m2) and is not a separate estimate.
//! * 8.11 (OEW as a linear function of MTOW, S_w and T_TO) needs the user's own fixed/variable
//!   split. Table 8.1's last row (340 + 0.1955 W_MTO + 231 S_w, kN) is a fit to one design, not a method.
//! * 8.12 to 8.23 (drag decomposition, L/D) belong to aerodynamics, not weights.
//! * 8.33 to 8.43 (optimum altitude, wing area and loading by iteration or closed-form optimizers)
//!   are design optimisation, not weight estimation. 8.20/8.36 to 8.41 could be added later.
//!
//! The book states that these equations are an illustration for sizing studies, calibrated on a
//! diffuse database, and that coefficients should be verified against in-house data. Known printed
//! inconsistency: Table 8.1 uses 0.038 W_MTO for the landing gear whereas Eq. 8.7 gives at least 0.039.

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

/// Newtons per pound-force (exact definition of the lbf).
pub const N_PER_LBF: f64 = 4.448_221_615_260_5;

/// Convert newtons to pounds-force.
pub fn n_to_lb(n: f64) -> f64 {
    n / N_PER_LBF
}

/// Empennage estimate, Section 8.3.4.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tail {
    /// Eq. 8.4, 250 N/m2 of planform: needs the horizontal and vertical tail arms `l_h`, `l_v` (m).
    /// Gives horizontal and vertical tail together (items 12 and 13).
    Area { l_h: f64, l_v: f64 },
    /// Eq. 8.5: horizontal tail as `r_h` of the wing weight, vertical tail as `r_v` of the fuselage
    /// weight. The book's typical values are 0.10 and 0.07.
    Fractions { r_h: f64, r_v: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    // Weights
    /// Maximum take-off weight (N).
    pub w_mto: f64,
    /// Maximum zero-fuel weight (N), used in the wing equation as `sqrt(W_MZF W_MTO)`.
    pub w_mzf: f64,
    /// Maximum landing weight (N). If `None`, Eq. 8.7 is used for the landing gear.
    #[serde(default)]
    pub w_ml: Option<f64>,
    // Wing
    /// Ultimate load factor: 1.5 times the limit load factor (2.5 above 50 000 lbf, so 3.75),
    /// also used in the fuselage floor term.
    pub n_ult: f64,
    /// Wing area (m2), span (m), taper ratio, chord-weighted mean thickness ratio, sweep (rad).
    pub s_w: f64,
    pub b_w: f64,
    pub taper: f64,
    pub t_c_mean: f64,
    pub sweep: f64,
    /// Reference span `b_ref`, 100 m (328 ft) for the book's examples.
    #[serde(default = "b_ref_default")]
    pub b_ref: f64,
    /// Specific weight of secondary structure `Omega_S`, 210 N/m2 (4.4 lbf/ft2) for a metal wing.
    #[serde(default = "omega_s_default")]
    pub omega_s: f64,
    // Fuselage
    /// Fuselage length (m) and equivalent diameter `0.5 (w + h)` (m).
    pub l_fus: f64,
    pub d_fus: f64,
    /// Shell weight coefficient `C_shell`, 60 N/m3 (0.38 lbf/ft3) for a single-deck cabin.
    #[serde(default = "c_shell_default")]
    pub c_shell: f64,
    /// Floor coefficient `Omega_fl`, 160 N/m2 (3.3 lbf/ft2) for a single-deck cabin.
    #[serde(default = "omega_fl_default")]
    pub omega_fl: f64,
    pub tail: Tail,
    // Power plant
    /// Total installed sea level static take-off thrust (N) and number of engines.
    pub t_to: f64,
    pub n_eng: f64,
    /// Scale-effect constant `(W_pp)_fix` per engine, 8000 N (1800 lbf).
    #[serde(default = "w_pp_fix_default")]
    pub w_pp_fix: f64,
    // Furnishings, operator's items
    /// Number of cabin decks (Eq. 8.10).
    pub n_deck: f64,
    /// Passenger seats and operator's item weight per seat (N): 350 two-class standard body short or
    /// medium range, 500 two-class wide body medium range, 700 three-class wide body long range.
    pub n_seats: f64,
    pub w_ops_per_seat: f64,
}

fn b_ref_default() -> f64 {
    100.0
}
fn omega_s_default() -> f64 {
    210.0
}
fn c_shell_default() -> f64 {
    60.0
}
fn omega_fl_default() -> f64 {
    160.0
}
fn w_pp_fix_default() -> f64 {
    8000.0
}

/// Fuselage reference length `l_ref` of Eq. 8.3 (m).
pub const L_REF_FUS: f64 = 1.5;
/// Reference length of Eq. 8.7 (m).
pub const L_REF_GEAR: f64 = 1100.0;

/// Eq. 8.1 wing structure (N): `0.0013 n_ult sqrt(W_MZF W_MTO) (eta_cp b/b_ref) A/((t/c)(cos L)^2) + Omega_S S`,
/// with `eta_cp = 0.36 sqrt(1 + taper)` and `A = b^2/S`.
pub fn wing_n(i: &Inputs) -> f64 {
    let eta_cp = 0.36 * (1.0 + i.taper).sqrt();
    let ar = i.b_w * i.b_w / i.s_w;
    0.0013 * i.n_ult * (i.w_mzf * i.w_mto).sqrt() * (eta_cp * i.b_w / i.b_ref) * ar
        / (i.t_c_mean * i.sweep.cos().powi(2))
        + i.omega_s * i.s_w
}

/// Eq. 8.3 fuselage structure (N): `C_shell d^2 (l + l_ref) + Omega_fl sqrt(n_ult) d l`.
pub fn fuselage_n(i: &Inputs) -> f64 {
    i.c_shell * i.d_fus.powi(2) * (i.l_fus + L_REF_FUS)
        + i.omega_fl * i.n_ult.sqrt() * i.d_fus * i.l_fus
}

/// Eq. 8.4 combined empennage weight (N); `s_w` in m2, lengths in m.
pub fn empennage_area_n(s_w: f64, l_fus: f64, d_fus: f64, l_h: f64, l_v: f64) -> f64 {
    250.0 * (0.2 * s_w.powf(1.5) + l_fus * d_fus * d_fus) * (l_h * l_v).powf(-0.5)
}

/// Eq. 8.6 landing gear (N).
pub fn landing_gear_n(w_mto: f64, w_ml: f64) -> f64 {
    0.025 * w_mto + 0.016 * w_ml
}

/// Eq. 8.7 landing gear (N) for a low-wing aircraft when the landing weight is unknown.
pub fn landing_gear_fraction_n(w_mto: f64, l_fus: f64) -> f64 {
    0.039 * (1.0 + l_fus / L_REF_GEAR) * w_mto
}

/// Eq. 8.8 power plant with pylons (N): `0.25 T_TO + N_eng (W_pp)_fix`.
pub fn power_plant_n(t_to: f64, n_eng: f64, w_pp_fix: f64) -> f64 {
    0.25 * t_to + n_eng * w_pp_fix
}

/// Eq. 8.9 airframe systems (N), lengths in metres.
pub fn systems_n(l_fus: f64, d_fus: f64) -> f64 {
    270.0 * l_fus * d_fus + 150.0 * l_fus
}

/// Eq. 8.10 furnishings and equipment (N), lengths in metres.
pub fn furnishings_n(l_fus: f64, d_fus: f64, n_deck: f64) -> f64 {
    12.0 * l_fus * d_fus * (3.0 * d_fus + 0.5 * n_deck + 1.0) + 3500.0
}

pub fn estimate(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Torenbeek jet transport (Advanced Aircraft Design, Eqs. 8.1-8.10)");
    let wing = wing_n(i);
    let fus = fuselage_n(i);
    b.push("Wing", Group::Structure, n_to_lb(wing), "Torenbeek Eq. 8.1");
    b.push(
        "Fuselage",
        Group::Structure,
        n_to_lb(fus),
        "Torenbeek Eq. 8.3",
    );
    match i.tail {
        Tail::Area { l_h, l_v } => {
            let w = empennage_area_n(i.s_w, i.l_fus, i.d_fus, l_h, l_v);
            b.push(
                "Empennage",
                Group::Structure,
                n_to_lb(w),
                "Torenbeek Eq. 8.4 (horizontal plus vertical tail)",
            );
        }
        Tail::Fractions { r_h, r_v } => {
            b.push(
                "Horizontal tail",
                Group::Structure,
                n_to_lb(r_h * wing),
                "Torenbeek Eq. 8.5 (r_h W_w)",
            );
            b.push(
                "Vertical tail",
                Group::Structure,
                n_to_lb(r_v * fus),
                "Torenbeek Eq. 8.5 (r_v W_fus)",
            );
        }
    }
    match i.w_ml {
        Some(w_ml) => b.push(
            "Landing gear",
            Group::Structure,
            n_to_lb(landing_gear_n(i.w_mto, w_ml)),
            "Torenbeek Eq. 8.6",
        ),
        None => b.push(
            "Landing gear",
            Group::Structure,
            n_to_lb(landing_gear_fraction_n(i.w_mto, i.l_fus)),
            "Torenbeek Eq. 8.7 (low wing, landing weight unknown)",
        ),
    }
    b.push(
        "Power plant and pylons",
        Group::Propulsion,
        n_to_lb(power_plant_n(i.t_to, i.n_eng, i.w_pp_fix)),
        "Torenbeek Eq. 8.8 (items 2 and 15)",
    );
    b.push(
        "Airframe systems",
        Group::Systems,
        n_to_lb(systems_n(i.l_fus, i.d_fus)),
        "Torenbeek Eq. 8.9",
    );
    b.push(
        "Furnishings and equipment",
        Group::Equipment,
        n_to_lb(furnishings_n(i.l_fus, i.d_fus, i.n_deck)),
        "Torenbeek Eq. 8.10",
    );
    b.push(
        "Operator's items",
        Group::Equipment,
        n_to_lb(i.n_seats * i.w_ops_per_seat),
        "Torenbeek Section 8.3.7 (N per seat), Table 8.1",
    );
    b
}

// ---- Section 8.5: thrust, power plant and fuel weight ----

/// Eq. 8.25 installed thrust lapse: `tau_bar = tau - q_sl (C_D S)_nac / T_TO`.
pub fn tau_bar(tau: f64, q_sl: f64, cds_nac: f64, t_to: f64) -> f64 {
    tau - q_sl * cds_nac / t_to
}

/// Eq. 8.26 sea level static thrust (N) from cruise: `(W/(tau_bar delta)) (C_Dbar/C_L)_cr`,
/// where `c_d_over_c_l` is the inverse of the airframe L/D.
pub fn takeoff_thrust_n(w: f64, tau_bar: f64, delta: f64, c_d_over_c_l: f64) -> f64 {
    w / (tau_bar * delta) * c_d_over_c_l
}

/// Eq. 8.27 power plant weight (N) with `mu_t` (typically 0.26) and `w_ref` (typically 8 kN) per engine.
pub fn power_plant_from_cruise_n(
    mu_t: f64,
    w: f64,
    tau_bar: f64,
    delta: f64,
    c_d_over_c_l: f64,
    n_eng: f64,
    w_ref: f64,
) -> f64 {
    mu_t * takeoff_thrust_n(w, tau_bar, delta, c_d_over_c_l) + n_eng * w_ref
}

/// Eq. 8.28 installed overall efficiency `eta_bar = eta_o tau_bar / tau`.
pub fn eta_bar(eta_o: f64, tau_bar: f64, tau: f64) -> f64 {
    eta_o * tau_bar / tau
}

/// Eq. 8.29 equivalent range `R_eq = (R_mis + R_lost)(1 - 0.5 W_misf/W_MTO)`, any consistent length unit.
pub fn equivalent_range(r_mis: f64, r_lost: f64, fuel_fraction: f64) -> f64 {
    (r_mis + r_lost) * (1.0 - 0.5 * fuel_fraction)
}

/// Eq. 8.30 mission fuel fraction `R_eq/(eta_bar H/g) (C_Dbar/C_L)`. `h_over_g` is the fuel heating
/// value divided by g (m), in the same length unit as `r_eq`.
pub fn mission_fuel_fraction(r_eq: f64, eta_bar: f64, h_over_g: f64, c_d_over_c_l: f64) -> f64 {
    r_eq / (eta_bar * h_over_g) * c_d_over_c_l
}

/// Eq. 8.32 propulsion function `F_prop = R_eq/(eta_bar H/g) + mu_T/(tau_bar delta)`.
pub fn f_prop(r_eq: f64, eta_bar: f64, h_over_g: f64, mu_t: f64, tau_bar: f64, delta: f64) -> f64 {
    r_eq / (eta_bar * h_over_g) + mu_t / (tau_bar * delta)
}

/// Eq. 8.31 propulsion weight fraction (power plant plus mission fuel):
/// `F_prop { C_Dp/C_L + delta q_sl (C_D S)_fix / W_MTO + K_L C_L }`.
#[allow(clippy::too_many_arguments)]
pub fn propulsion_fraction(
    f_prop: f64,
    c_dp_breve: f64,
    c_l: f64,
    delta: f64,
    q_sl: f64,
    cds_fix: f64,
    w_mto: f64,
    k_l: f64,
) -> f64 {
    f_prop * (c_dp_breve / c_l + delta * q_sl * cds_fix / w_mto + k_l * c_l)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Geometry inferred to be near the book's baseline (Figure 8.1, 185 seats, 1100 kN MTOW): the
    /// book prints only the resulting weights (Table 8.1), not the dimensions.
    fn baseline() -> Inputs {
        Inputs {
            w_mto: 1.1e6,
            w_mzf: 0.8e6,
            w_ml: None,
            n_ult: 3.75,
            s_w: 195.0,
            b_w: 44.0,
            taper: 0.25,
            t_c_mean: 0.11,
            sweep: 28f64.to_radians(),
            b_ref: 100.0,
            omega_s: 210.0,
            l_fus: 45.0,
            d_fus: 5.0,
            c_shell: 60.0,
            omega_fl: 160.0,
            tail: Tail::Fractions {
                r_h: 0.10,
                r_v: 0.07,
            },
            t_to: 275e3,
            n_eng: 2.0,
            w_pp_fix: 8000.0,
            n_deck: 1.0,
            n_seats: 185.0,
            w_ops_per_seat: 400.0,
        }
    }

    #[test]
    fn conversion_helper() {
        assert!((n_to_lb(4.4482216152605) - 1.0).abs() < 1e-12);
        // The book quotes 210 N/m2 as 4.4 lbf/ft2.
        let psf = n_to_lb(210.0) * 0.092_903_04;
        assert!((psf - 4.386).abs() < 0.01);
    }

    #[test]
    fn table_8_1_power_plant_operator_items_empennage() {
        // Eq. 8.8: 0.25 * 275 + 2 * 8 = 84.75 kN, printed 85.
        assert!((power_plant_n(275e3, 2.0, 8000.0) - 84_750.0).abs() < 1e-6);
        // 400 N per seat, 185 seats = 74 kN.
        let b = estimate(&baseline());
        assert!((b.get("Operator's items").unwrap() - n_to_lb(74_000.0)).abs() < 1e-6);
        // Eq. 8.5 with the Table 8.1 wing and fuselage: 0.10 * 121 + 0.07 * 142 = 22.04, printed 22.
        assert!((0.10 * 121.0 + 0.07 * 142.0 - 22.0_f64).abs() < 0.05);
    }

    #[test]
    fn table_8_1_sums_to_600_kn() {
        let parts = [121.0, 142.0, 22.0, 42.0, 85.0, 66.0, 48.0, 74.0];
        assert!((parts.iter().sum::<f64>() - 600.0).abs() < 1e-9);
    }

    #[test]
    fn fuselage_hand_calculation() {
        // 60 * 25 * 46.5 + 160 * sqrt(3.75) * 5 * 45 = 69750 + 69714.2 = 139 464 N
        let w = fuselage_n(&baseline());
        let want = 69_750.0 + 160.0 * 3.75f64.sqrt() * 225.0;
        assert!((w - want).abs() < 1e-6);
        assert!(
            (w / 1000.0 - 142.0).abs() / 142.0 < 0.03,
            "Table 8.1 gives 142 kN"
        );
    }

    #[test]
    fn systems_and_furnishings_near_table() {
        let i = baseline();
        // 270*225 + 150*45 = 67 500 N (Table 8.1: 66 kN)
        assert!((systems_n(i.l_fus, i.d_fus) - 67_500.0).abs() < 1e-9);
        // 12*225*(15 + 0.5 + 1) + 3500 = 48 050 N (Table 8.1: 48 kN)
        assert!((furnishings_n(i.l_fus, i.d_fus, 1.0) - 48_050.0).abs() < 1e-9);
    }

    #[test]
    fn wing_hand_calculation() {
        let i = baseline();
        let eta = 0.36 * 1.25f64.sqrt();
        let ar = 44.0 * 44.0 / 195.0;
        let c = 28f64.to_radians().cos();
        let want = 0.0013 * 3.75 * (0.8e6f64 * 1.1e6).sqrt() * (eta * 44.0 / 100.0) * ar
            / (0.11 * c * c)
            + 210.0 * 195.0;
        assert!((wing_n(&i) - want).abs() < 1e-6 * want);
        // Same order as the 121 kN of Table 8.1.
        assert!(want > 90_000.0 && want < 160_000.0, "wing {want}");
    }

    #[test]
    fn landing_gear_equations() {
        assert!((landing_gear_n(1.1e6, 0.9e6) - (27_500.0 + 14_400.0)).abs() < 1e-9);
        let f = landing_gear_fraction_n(1.1e6, 55.0);
        assert!((f - 0.039 * 1.05 * 1.1e6).abs() < 1e-6);
    }

    #[test]
    fn empennage_area_hand_calculation() {
        // 250 (0.2 * 195^1.5 + 45*25) / sqrt(25*20)
        let want = 250.0 * (0.2 * 195f64.powf(1.5) + 1125.0) / 500f64.sqrt();
        assert!((empennage_area_n(195.0, 45.0, 5.0, 25.0, 20.0) - want).abs() < 1e-9);
    }

    #[test]
    fn buildup_is_in_pounds_and_complete() {
        let i = baseline();
        let b = estimate(&i);
        let n = wing_n(&i)
            + fuselage_n(&i) * 1.07
            + wing_n(&i) * 0.10
            + landing_gear_fraction_n(i.w_mto, i.l_fus)
            + power_plant_n(i.t_to, i.n_eng, i.w_pp_fix)
            + systems_n(i.l_fus, i.d_fus)
            + furnishings_n(i.l_fus, i.d_fus, i.n_deck)
            + 185.0 * 400.0;
        assert!((b.total_lb() - n_to_lb(n)).abs() < 1e-6 * n_to_lb(n));
        // Operating empty weight of the order of the 600 kN in Table 8.1.
        assert!(n > 500_000.0 && n < 700_000.0, "OEW {n}");
        let mut i2 = i;
        i2.tail = Tail::Area {
            l_h: 25.0,
            l_v: 20.0,
        };
        i2.w_ml = Some(0.9e6);
        let b2 = estimate(&i2);
        assert!(b2.get("Empennage").is_some() && b2.get("Landing gear").is_some());
    }

    #[test]
    fn section_8_5_chain() {
        // delta 0.2, tau_bar 0.8, L/D 18: T_TO = W/(0.16) / 18
        let t = takeoff_thrust_n(1.0e6, 0.8, 0.2, 1.0 / 18.0);
        assert!((t - 1.0e6 / 0.16 / 18.0).abs() < 1e-6);
        let w = power_plant_from_cruise_n(0.26, 1.0e6, 0.8, 0.2, 1.0 / 18.0, 2.0, 8000.0);
        assert!((w - (0.26 * t + 16_000.0)).abs() < 1e-6);
        assert!((tau_bar(0.9, 20_000.0, 1.0, 400_000.0) - 0.85).abs() < 1e-12);
        assert!((eta_bar(0.33, 0.8, 0.9) - 0.33 * 0.8 / 0.9).abs() < 1e-12);
        let r_eq = equivalent_range(5_000e3, 300e3, 0.2);
        assert!((r_eq - 5_300e3 * 0.9).abs() < 1e-6);
        // H/g for kerosene 43e6 J/kg / 9.80665
        let hg = 43e6 / 9.80665;
        let ff = mission_fuel_fraction(r_eq, 0.33, hg, 1.0 / 18.0);
        assert!((ff - r_eq / (0.33 * hg) / 18.0).abs() < 1e-12);
        let fp = f_prop(r_eq, 0.33, hg, 0.26, 0.8, 0.2);
        let prop = propulsion_fraction(fp, 0.008, 0.5, 0.2, 1.0, 1.0, 1.0, 0.04);
        assert!((prop - fp * (0.016 + 0.2 + 0.02)).abs() < 1e-12);
    }
}
