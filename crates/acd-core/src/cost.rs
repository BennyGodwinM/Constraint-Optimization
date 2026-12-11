//! Acquisition cost: the modified DAPCA IV model of Raymer, *Aircraft Design: A Conceptual Approach*,
//! 6th ed., Ch. 18, Eqs. 18.1 to 18.9 (SI forms, 2012 US dollars). Equations checked against the
//! rendered book page (PDF p. 728 and 729).
//!
//! DAPCA assumes the engine and avionics costs are supplied. When they are not, this module uses
//! Raymer's turbojet engine equation (jets) or a per-kW placeholder (propellers). Treat the result as a trade-study ranking
//! number, not a price quote.

use crate::atmosphere::isa;
use crate::constraints::{Constraint, ConstraintKind};
use serde::{Deserialize, Serialize};

/// `[mdo.cost]` project section, the same keys and defaults as the Python engine
/// (`python/acd_mdo/physics.py`, `COST_DEFAULTS`). Every field has a default.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CostInputs {
    /// Production quantity Q (lesser of the run or five years).
    #[serde(default = "d_quantity")]
    pub quantity: f64,
    /// Flight-test aircraft (Raymer: typically 2 to 6).
    #[serde(default = "d_fta")]
    pub flight_test_aircraft: f64,
    /// Engines per aircraft.
    #[serde(default = "one")]
    pub engines: f64,
    /// Maximum speed (kt). When absent, the fastest speed among the enabled constraints is used.
    #[serde(default)]
    pub max_speed_kt: Option<f64>,
    /// Cargo airplane: quality-control factor 0.076 instead of 0.133.
    #[serde(default)]
    pub cargo: bool,
    /// Hour multiplier for non-aluminium airframes (graphite-epoxy 1.1 to 1.8, titanium 1.1 to 1.8, steel 1.5 to 2).
    #[serde(default = "one")]
    pub material_factor: f64,
    /// Raymer suggests about 1.2 for modern (stealth/composite) designs.
    #[serde(default = "one")]
    pub modern_factor: f64,
    #[serde(default)]
    pub wrap_rates: WrapRates,
    /// USD per engine; absent uses Raymer's turbojet equation (jets) or 150 USD/kW (propellers, an assumption).
    #[serde(default)]
    pub engine_unit_cost: Option<f64>,
    /// Turbine inlet temperature (K) for the jet engine equation.
    #[serde(default = "d_tit")]
    pub turbine_inlet_k: f64,
    /// Avionics cost per aircraft (USD; Raymer 4000 to 8000 USD/lb).
    #[serde(default)]
    pub avionics_cost: f64,
    /// Escalation factor from 2012 dollars to the year wanted.
    #[serde(default = "one")]
    pub escalation: f64,
}

/// Wrap rates (USD/hour, 2012 dollars).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WrapRates {
    #[serde(default = "d_re")]
    pub engineering: f64,
    #[serde(default = "d_rt")]
    pub tooling: f64,
    #[serde(default = "d_rq")]
    pub quality: f64,
    #[serde(default = "d_rm")]
    pub manufacturing: f64,
}

impl Default for WrapRates {
    fn default() -> Self {
        WrapRates {
            engineering: d_re(),
            tooling: d_rt(),
            quality: d_rq(),
            manufacturing: d_rm(),
        }
    }
}

fn one() -> f64 {
    1.0
}
fn d_quantity() -> f64 {
    200.0
}
fn d_fta() -> f64 {
    4.0
}
fn d_tit() -> f64 {
    1600.0
}
fn d_re() -> f64 {
    115.0
}
fn d_rt() -> f64 {
    118.0
}
fn d_rq() -> f64 {
    108.0
}
fn d_rm() -> f64 {
    98.0
}

impl Default for CostInputs {
    fn default() -> Self {
        toml::from_str("").expect("defaults")
    }
}

/// Itemised result (USD, escalated).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CostBreakdown {
    pub engineering: f64,
    pub tooling: f64,
    pub manufacturing: f64,
    pub quality_control: f64,
    pub development_support: f64,
    pub flight_test: f64,
    pub materials: f64,
    pub engines: f64,
    pub avionics: f64,
    /// RDT&E plus flyaway for the whole run (Eq. 18.9).
    pub total: f64,
    /// Total divided by the production quantity.
    pub per_aircraft: f64,
}

/// Fastest speed (km/h) among enabled constraints; 0 if none define a speed.
pub fn max_speed_kmh(constraints: &[Constraint]) -> f64 {
    let mut best = 0.0_f64;
    for c in constraints.iter().filter(|c| c.enabled) {
        let (alt, mach, speed) = match &c.kind {
            ConstraintKind::Cruise {
                altitude,
                mach,
                speed,
            }
            | ConstraintKind::Turn {
                altitude,
                mach,
                speed,
                ..
            }
            | ConstraintKind::Climb {
                altitude,
                mach,
                speed,
                ..
            }
            | ConstraintKind::SpecificExcessPower {
                altitude,
                mach,
                speed,
                ..
            } => (altitude.0, *mach, *speed),
            _ => continue,
        };
        let v = match (mach, speed) {
            (Some(m), _) => m * isa(alt).sound_speed,
            (None, Some(s)) => s.0,
            _ => 0.0,
        };
        best = best.max(v * 3.6);
    }
    best
}

/// Highest Mach among enabled constraints that give one (0.9 when none do, as the Python engine).
pub fn max_mach(constraints: &[Constraint]) -> f64 {
    let m = constraints
        .iter()
        .filter(|c| c.enabled)
        .filter_map(|c| match &c.kind {
            ConstraintKind::Cruise { mach, .. }
            | ConstraintKind::Turn { mach, .. }
            | ConstraintKind::Climb { mach, .. }
            | ConstraintKind::SpecificExcessPower { mach, .. } => *mach,
            _ => None,
        })
        .fold(0.0_f64, f64::max);
    if m > 0.0 {
        m
    } else {
        0.9
    }
}

/// DAPCA IV for an empty mass `we` (kg), fastest constraint speed `v_kmh`, maximum Mach `max_mach`
/// and total installed thrust (N) or power (W) `installed`.
pub fn estimate(
    c: &CostInputs,
    we: f64,
    v_kmh: f64,
    max_mach: f64,
    installed: f64,
    propeller: bool,
) -> CostBreakdown {
    let v = c
        .max_speed_kt
        .map(|kt| kt * 1.852)
        .unwrap_or(v_kmh)
        .max(1.0);
    let q = c.quantity.max(1.0);
    let k = c.material_factor * c.modern_factor;
    let r = &c.wrap_rates;
    let he = 5.18 * we.powf(0.777) * v.powf(0.894) * q.powf(0.163) * k;
    let ht = 7.22 * we.powf(0.777) * v.powf(0.696) * q.powf(0.263) * k;
    let hm = 10.5 * we.powf(0.82) * v.powf(0.484) * q.powf(0.641) * k;
    let hq = if c.cargo { 0.076 } else { 0.133 } * hm;
    let cd = 67.4 * we.powf(0.630) * v.powf(1.3);
    let cf = 1947.0 * we.powf(0.325) * v.powf(0.822) * c.flight_test_aircraft.max(0.0).powf(1.21);
    let cm = 31.2 * we.powf(0.921) * v.powf(0.621) * q.powf(0.799);
    let n_eng = c.engines.max(1.0);
    let per_engine = c.engine_unit_cost.unwrap_or_else(|| {
        let each = installed / n_eng;
        if propeller {
            each / 1000.0 * 150.0
        } else {
            // Eq. 18.8 (mks): Tmax in kN.
            3112.0 * (9.66 * each / 1000.0 + 243.25 * max_mach + 1.74 * c.turbine_inlet_k - 2228.0)
        }
    });
    let eng_total = per_engine.max(0.0) * q * n_eng;
    let av = c.avionics_cost * q * n_eng;
    let e = c.escalation;
    let (eng_c, tool_c, mfg_c, qc_c) = (
        he * r.engineering * e,
        ht * r.tooling * e,
        hm * r.manufacturing * e,
        hq * r.quality * e,
    );
    let (cd, cf, cm, eng_total, av) = (cd * e, cf * e, cm * e, eng_total * e, av * e);
    let total = eng_c + tool_c + mfg_c + qc_c + cd + cf + cm + eng_total + av;
    CostBreakdown {
        engineering: eng_c,
        tooling: tool_c,
        manufacturing: mfg_c,
        quality_control: qc_c,
        development_support: cd,
        flight_test: cf,
        materials: cm,
        engines: eng_total,
        avionics: av,
        total,
        per_aircraft: total / q,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_check_eq_18_1_to_18_7() {
        let c = CostInputs {
            quantity: 100.0,
            flight_test_aircraft: 4.0,
            engine_unit_cost: Some(0.0),
            ..Default::default()
        };
        let b = estimate(&c, 5000.0, 800.0, 0.8, 0.0, true);
        let he = 5.18 * 5000f64.powf(0.777) * 800f64.powf(0.894) * 100f64.powf(0.163);
        assert!((b.engineering - he * 115.0).abs() < 1e-6 * b.engineering);
        let hm = 10.5 * 5000f64.powf(0.82) * 800f64.powf(0.484) * 100f64.powf(0.641);
        assert!((b.quality_control - 0.133 * hm * 108.0).abs() < 1e-6 * b.quality_control);
        let sum = b.engineering
            + b.tooling
            + b.manufacturing
            + b.quality_control
            + b.development_support
            + b.flight_test
            + b.materials;
        assert!((b.total - sum).abs() < 1e-6 * sum);
    }

    #[test]
    fn cost_grows_with_weight_and_quantity() {
        let c = CostInputs::default();
        let a = estimate(&c, 3000.0, 600.0, 0.8, 1e5, false);
        assert!(estimate(&c, 4000.0, 600.0, 0.8, 1e5, false).total > a.total);
        let big = CostInputs {
            quantity: 400.0,
            ..c
        };
        assert!(estimate(&big, 3000.0, 600.0, 0.8, 1e5, false).total > a.total);
        assert!(
            estimate(&big, 3000.0, 600.0, 0.8, 1e5, false).per_aircraft
                < estimate(&CostInputs::default(), 3000.0, 600.0, 0.8, 1e5, false).per_aircraft
                    * 1.3
        );
    }

    #[test]
    fn unknown_key_rejected() {
        assert!(toml::from_str::<CostInputs>("bogus = 1").is_err());
    }

    #[test]
    fn set_cost_inputs_round_trips_through_project() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/tactical_airlifter.toml"
        ))
        .unwrap();
        let mut p = crate::project::Project::from_toml(&text).unwrap();
        let mut c = p.cost_inputs().unwrap();
        c.quantity = 321.0;
        c.max_speed_kt = Some(450.0);
        p.set_cost_inputs(&c).unwrap();
        let again = crate::project::Project::from_toml(&toml::to_string(&p).unwrap()).unwrap();
        assert_eq!(again.cost_inputs().unwrap(), c);
    }
}
