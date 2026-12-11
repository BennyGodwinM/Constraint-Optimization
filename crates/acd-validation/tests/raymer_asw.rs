//! Raymer, *Aircraft Design: A Conceptual Approach*, 6th ed., Ch. 3 "Sizing from a Conceptual
//! Sketch", Sec. 3.6 Design Example: ASW Aircraft, Box 3.1 (p. 46), Box 3.2 range trade (p. 48),
//! Box 3.3 payload trade (p. 49). Cruise L/D = 0.866 (L/D)max = 13.9, loiter L/D = 16, SFC 0.5
//! (cruise) and 0.4 (loiter) 1/h, Mach 0.6 at 30 000 ft, avionics 10 000 lb + crew 800 lb,
//! empty weight We/W0 = 0.93 W0^-0.07 (military cargo / bomber, Table 3.1, W0 in lb).

use acd_core::constraints::Aero;
use acd_core::layout::ResolvedLayout;
use acd_core::mission::{fuel_fraction, Segment};
use acd_core::sizing::{size_core, Masses};
use acd_core::weights::{RaymerClass, WeightModel};
use acd_validation::*;
use serde_json::json;

const LB: f64 = 0.45359237;
const LD_MAX: f64 = 16.0;

/// Polar with (L/D)max = 16 and the cruise lift coefficient at which L/D = 0.866 * 16.
fn polar() -> (Aero, f64) {
    let cd0: f64 = 0.015;
    let k1 = (0.5 / LD_MAX).powi(2) / cd0;
    let ld = 0.866 * LD_MAX;
    // Smaller root of k1 ld CL^2 - CL + ld cd0 = 0.
    let disc = (1.0 - 4.0 * ld * ld * k1 * cd0).sqrt();
    let cl = (1.0 - disc) / (2.0 * ld * k1);
    (aero(cd0, k1, 2.0), cl)
}

fn seg(v: serde_json::Value) -> Segment {
    serde_json::from_value(v).unwrap()
}

/// W_i / W_{i-1} of one segment evaluated alone at beta = 1 (the book holds L/D constant).
fn alone(s: Segment, ws: f64) -> f64 {
    let (a, _) = polar();
    fuel_fraction(&[s], &a, ws, 1.0).end_fraction
}

fn cruise(range_nmi: f64, ws: f64) -> f64 {
    alone(
        seg(
            json!({"type":"cruise","name":"c","range":format!("{range_nmi} nmi"),"altitude":"30000 ft","mach":0.6,"sfc":"0.5 1/h"}),
        ),
        ws,
    )
}
fn loiter(hours: f64) -> f64 {
    let (a, _) = polar();
    let s =
        seg(json!({"type":"loiter","name":"l","endurance":format!("{hours} h"),"sfc":"0.4 1/h"}));
    fuel_fraction(&[s], &a, 1.0, 1.0).end_fraction
}

fn ws_cruise() -> f64 {
    let (_, cl) = polar();
    let atm = acd_core::atmosphere::isa(30_000.0 * FT);
    let v = 0.6 * atm.sound_speed;
    cl * 0.5 * atm.density * v * v
}

/// W0 (lb) from the fuel fraction and the payload, using Raymer's statistical empty weight.
fn w0_lb(fuel_frac: f64, payload_lb: f64) -> f64 {
    let m: Masses = serde_json::from_value(json!({"payload": payload_lb * LB})).unwrap();
    let (a, _) = polar();
    let model = WeightModel::Raymer {
        class: RaymerClass::MilitaryCargoBomber,
        composite: false,
        variable_sweep: false,
        adjust: Default::default(),
    };
    let c = size_core(
        &m,
        &model,
        &ResolvedLayout::default(),
        fuel_frac,
        &a,
        3000.0,
        0.5,
    )
    .expect("sizing closes");
    c.w0 / LB
}

#[test]
fn box_3_1_segment_weight_fractions() {
    let ws = ws_cruise();
    assert_rel("W3/W2 cruise 1500 nmi", cruise(1500.0, ws), 0.858, 2e-3);
    assert_rel("W4/W3 loiter 3 h", loiter(3.0), 0.9277, 1e-3);
    assert_rel("W6/W5 loiter 20 min", loiter(1.0 / 3.0), 0.9917, 1e-3);
}

#[test]
fn box_3_1_mission_fraction_and_takeoff_weight() {
    let ws = ws_cruise();
    let c = cruise(1500.0, ws);
    let end = 0.97 * 0.985 * c * loiter(3.0) * c * loiter(1.0 / 3.0) * 0.995;
    assert_rel("W7/W0", end, 0.6441, 1e-3);
    let ff = 1.06 * (1.0 - end);
    assert_rel("Wf/W0", ff, 0.3773, 2e-3);
    assert_rel("W0 (lb), p. 46", w0_lb(ff, 10_800.0), 56_702.0, 5e-3);
}

/// Box 3.2: range trade, 1000 and 2000 nmi.
#[test]
fn box_3_2_range_trade() {
    let ws = ws_cruise();
    for (r, w0) in [(1000.0, 42_372.0), (2000.0, 80_217.0)] {
        let c = cruise(r, ws);
        let end = 0.97 * 0.985 * c * loiter(3.0) * c * loiter(1.0 / 3.0) * 0.995;
        assert_rel(
            &format!("W0 for {r} nmi"),
            w0_lb(1.06 * (1.0 - end), 10_800.0),
            w0,
            6e-3,
        );
    }
}

/// Box 3.3: payload trade (avionics 5000 and 15 000 lb plus 800 lb crew), fuel fraction unchanged.
#[test]
fn box_3_3_payload_trade() {
    for (pay, w0) in [(5_800.0, 33_318.0), (15_800.0, 78_866.0)] {
        assert_rel(
            &format!("W0 for payload {pay} lb"),
            w0_lb(0.3773, pay),
            w0,
            5e-3,
        );
    }
}
