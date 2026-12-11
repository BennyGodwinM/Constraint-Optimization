//! Roskam, *Airplane Design Part V: Component Weight Estimation*, Ch. 4 Sec. 4.3 worked examples
//! (Class II structure weights): Selene twin propeller (Table 4.1a, p. 50), Ourania jet transport
//! (Table 4.2a, p. 62) and Eris fighter (Table 4.3a, p. 63). Inputs are the book's "Step 6" lists.
//!
//! The book's "Use as Class II" column is a judgement between the method columns, so the engine's
//! line (the mean of the two methods the book gives) is checked against the method columns and
//! must fall within 12 % of the book's chosen value.

use acd_core::component_weights::roskam_part5::*;
use std::f64::consts::PI;

fn deg(x: f64) -> f64 {
    x * PI / 180.0
}
fn close(label: &str, got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want,
        "{label}: got {got:.1}, book {want:.1} (tol {:.1}%)",
        tol * 100.0
    );
}

// ---- Selene (twin propeller), p. 48 inputs and p. 50 Table 4.1a -------------------------

/// Printed `n_ult = 5.16` does not reproduce the USAF column; the tables correspond to 6.6.
#[test]
fn selene_usaf_column_needs_n_ult_6_6_not_the_printed_5_16() {
    let usaf = |n: f64| wing_usaf(7900.0, n, 8.0, deg(9.0), 172.0, 0.4, 0.17, 248.0);
    close("USAF wing, n = 6.6", usaf(6.6), 580.0, 0.02);
    assert!(
        (usaf(5.16) - 580.0).abs() > 0.1 * 580.0,
        "with the printed 5.16 the wing is 499 lb, 14 % low"
    );
    close(
        "USAF fuselage, n = 6.6",
        fuselage_usaf(7900.0, 6.6, 39.3, 4.5, 5.5, 248.0),
        830.0,
        0.01,
    );
    let emp =
        htail_usaf(7900.0, 6.6, 58.0, 24.3, 14.9, 0.53) + vtail_usaf(7900.0, 6.6, 38.0, 6.16, 0.66);
    close("USAF empennage, n = 6.6", emp, 149.0, 0.01);
    close(
        "Torenbeek empennage, n = 6.6",
        empennage_torenbeek_light(6.6, 38.0, 58.0),
        155.0,
        0.01,
    );
    close("USAF gear", gear_usaf(6.0, 7505.0, 5.7), 196.0, 0.01);
}

/// Known book inconsistency recorded as a characterisation: Table 4.1a's Torenbeek wing (410 lb)
/// is not reproduced by Eq. 5.5 from the printed inputs (541 lb at n = 6.6).
#[test]
fn selene_torenbeek_wing_and_gear_do_not_match_the_printed_inputs() {
    let tor = wing_torenbeek_light(7900.0, 37.1, deg(9.0), 6.6, 172.0, 1.13);
    assert!(
        tor > 1.2 * 410.0 && tor < 1.4 * 410.0,
        "Torenbeek wing {tor}"
    );
    let (main, nose) = gear_torenbeek(GearType::CivilRetractable, false, 7900.0);
    assert!(
        (main + nose - 313.0).abs() > 0.1 * 313.0,
        "Torenbeek gear {} vs book 313",
        main + nose
    );
}

// ---- Ourania (jet transport), Table 4.2a -------------------------------------------------

#[test]
fn ourania_method_columns_pp_62() {
    close(
        "GD wing",
        wing_gd_transport(1296.0, 10.0, 0.85, 127_000.0, 3.75, 0.32, 0.13, deg(33.5)),
        11_753.0,
        0.002,
    );
    close(
        "Torenbeek wing",
        wing_torenbeek_transport(127_000.0 - 25_850.0, 113.8, deg(33.5), 3.75, 1296.0, 2.26),
        15_973.0,
        0.002,
    );
    close(
        "GD fuselage",
        fuselage_gd(1.0, 461.0, 127_000.0, 124.3, 13.2),
        15_748.0,
        0.002,
    );
    close(
        "GD nacelles",
        nacelle_gd_turbofan(2.0, 28.3, 11.7, 20.0),
        2_722.0,
        0.002,
    );
    close("GD gear", gear_gd(127_000.0), 3_663.0, 0.002);
    close(
        "GD horizontal tail",
        htail_gd(127_000.0, 3.75, 254.0, 35.6, 1.30, 12.5, 32.5),
        949.0,
        0.002,
    );
    close(
        "Torenbeek horizontal tail",
        htail_torenbeek(1.1, 254.0, 369.0, deg(33.5)),
        1_218.0,
        0.005,
    );
    close(
        "Torenbeek vertical tail",
        vtail_torenbeek(1.0, 200.0, 369.0, deg(33.5)),
        829.0,
        0.005,
    );
}

// ---- Eris (fighter), Table 4.3a ----------------------------------------------------------

#[test]
fn eris_gd_columns_p63() {
    close(
        "GD wing",
        wing_gd_fighter_usaf(1.0, 11.0, 61_660.0, 0.10, deg(3.5), 0.5, 6.0, 787.0),
        9_490.0,
        0.002,
    );
    close(
        "GD horizontal tail",
        htail_gd(61_660.0, 11.0, 93.0, 18.3, 0.51, 11.9, 32.3),
        720.0,
        0.002,
    );
    close(
        "GD fuselage",
        fuselage_gd_fighter(1.25, 1072.0, 61_660.0, 41.3, 6.83),
        5_044.0,
        0.002,
    );
    close("GD gear", gear_gd(61_660.0), 1_996.0, 0.002);
    let (main, nose) = gear_torenbeek(GearType::JetTrainerBusinessJet, true, 61_660.0);
    close("Torenbeek main gear", main, 1_603.0, 0.002);
    close("Torenbeek nose gear", nose, 267.0, 0.005);
}

/// The assembled buildup lines sit between the two printed method columns and near the book's
/// "use as Class II" column (Ourania: wing 13 797, nacelles 2 641, gear 4 620; Eris: gear 2 211).
#[test]
fn assembled_lines_bracket_the_printed_methods_and_the_book_choice() {
    let ourania = Inputs {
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
    };
    let b = estimate(&ourania);
    let wing = b.get("Wing").unwrap();
    assert!(wing > 11_753.0 && wing < 15_973.0);
    close("wing vs book choice", wing, 13_797.0, 0.12);
    close(
        "nacelles vs book choice",
        b.get("Nacelles").unwrap(),
        2_641.0,
        0.12,
    );
    close(
        "landing gear vs book choice",
        b.get("Landing gear").unwrap(),
        4_620.0,
        0.12,
    );
}
