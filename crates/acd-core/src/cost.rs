//! Acquisition cost: the modified DAPCA IV model of Raymer, *Aircraft Design: A Conceptual Approach*,
//! 6th ed., Ch. 18, Eqs. 18.1 to 18.9 (SI forms, 2012 US dollars). Equations checked against the
//! rendered book page (PDF p. 728 and 729).
//!
//! DAPCA assumes the engine and avionics costs are supplied. When they are not, this module uses
//! Raymer's turbojet engine equation (jets) or a per-kW placeholder (propellers), and
//! avionics at a per-kg rate from the same chapter. Treat the result as a trade-study ranking
//! number, not a price quote.

use crate::atmosphere::isa;
use crate::constraints::{Constraint, ConstraintKind};
use serde::{Deserialize, Serialize};

/// `[cost]` project section. Every field has a default.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CostInputs {
    /// Production quantity Q (lesser of the run or five years).
    #[serde(default = "d_quantity")]
    pub quantity: f64,
    /// Flight-test aircraft (Raymer: typically 2 to 6).
    #[serde(default = "d_fta")]
    pub flight_test_aircraft: f64,
    /// Cargo airplane: quality-control factor 0.076 instead of 0.133.
    #[serde(default)]
    pub cargo: bool,
    /// Hour multiplier for non-aluminium airframes (graphite-epoxy 1.1 to 1.8, titanium 1.1 to 1.8, steel 1.5 to 2).
    #[serde(default = "one")]
    pub material_factor: f64,
    /// Extra multiplier for modern designs; Raymer suggests about 1.2 for stealth/composite-era aircraft.
    #[serde(default = "one")]
    pub modern_factor: f64,
    /// Maximum speed (km/h). When absent, the fastest speed among the enabled constraints is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_speed_kmh: Option<f64>,
    /// Number of engines per aircraft.
    #[serde(default = "d_engines")]
    pub engines: f64,
    /// Turbine inlet temperature (K) for the engine cost equation (jets).
    #[serde(default = "d_tit")]
    pub turbine_inlet_k: f64,
    /// Cost per engine (USD). Overrides the built-in engine cost estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_cost: Option<f64>,
    /// Propeller engines: USD per installed kW when `engine_cost` is absent (placeholder, 2012 USD).
    #[serde(default = "d_prop_kw")]
    pub engine_usd_per_kw: f64,
    /// Avionics mass (kg) times USD per kg (Raymer: 9,000 to 18,000 per kg, 2012 USD).
    #[serde(default)]
    pub avionics_mass: f64,
    #[serde(default = "d_av_rate")]
    pub avionics_usd_per_kg: f64,
    /// Interior allowance per passenger (USD; Raymer: 3500 jet, 1700 regional, 850 GA) and passengers.
    #[serde(default)]
    pub interior_usd_per_pax: f64,
    #[serde(default)]
    pub passengers: f64,
    /// Wrap rates (USD/hour, 2012): engineering, tooling, quality control, manufacturing.
    #[serde(default = "d_re")]
    pub rate_engineering: f64,
    #[serde(default = "d_rt")]
    pub rate_tooling: f64,
    #[serde(default = "d_rq")]
    pub rate_quality: f64,
    #[serde(default = "d_rm")]
    pub rate_manufacturing: f64,
    /// Escalation factor from 2012 dollars to the year of interest.
    #[serde(default = "one")]
    pub escalation: f64,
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
fn d_engines() -> f64 {
    1.0
}
fn d_tit() -> f64 {
    1450.0
}
fn d_prop_kw() -> f64 {
    250.0
}
fn d_av_rate() -> f64 {
    13_500.0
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
    pub interiors: f64,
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
            ConstraintKind::Cruise { altitude, mach, speed }
            | ConstraintKind::Turn { altitude, mach, speed, .. }
            | ConstraintKind::Climb { altitude, mach, speed, .. }
            | ConstraintKind::SpecificExcessPower { altitude, mach, speed, .. } => (altitude.0, *mach, *speed),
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

/// DAPCA IV for an empty mass `we` (kg), maximum speed `v_kmh`, and total installed thrust (N) or
/// power (W) `installed`. `v_kmh` is taken from the inputs when set.
pub fn estimate(c: &CostInputs, we: f64, v_kmh: f64, installed: f64, propeller: bool) -> CostBreakdown {
    let v = c.max_speed_kmh.unwrap_or(v_kmh).max(1.0);
    let q = c.quantity.max(1.0);
    let k = c.material_factor * c.modern_factor;
    let he = 5.18 * we.powf(0.777) * v.powf(0.894) * q.powf(0.163) * k;
    let ht = 7.22 * we.powf(0.777) * v.powf(0.696) * q.powf(0.263) * k;
    let hm = 10.5 * we.powf(0.82) * v.powf(0.484) * q.powf(0.641) * k;
    let hq = if c.cargo { 0.076 } else { 0.133 } * hm;
    let cd = 67.4 * we.powf(0.630) * v.powf(1.3) * c.modern_factor;
    let cf = 1947.0 * we.powf(0.325) * v.powf(0.822) * c.flight_test_aircraft.max(0.0).powf(1.21) * c.modern_factor;
    let cm = 31.2 * we.powf(0.921) * v.powf(0.621) * q.powf(0.799) * c.modern_factor;
    let n_eng = c.engines.max(1.0);
    let per_engine = c.engine_cost.unwrap_or_else(|| {
        let each = installed / n_eng;
        if propeller {
            each / 1000.0 * c.engine_usd_per_kw
        } else {
            // Eq. 18.8 (mks): Tmax in kN, Mmax maximum Mach number at sea level standard speed of sound.
            let mmax = v / 3.6 / isa(0.0).sound_speed;
            3112.0 * (9.66 * each / 1000.0 + 243.25 * mmax + 1.74 * c.turbine_inlet_k - 2228.0)
        }
    });
    let eng_total = per_engine.max(0.0) * q * n_eng;
    let av = c.avionics_mass * c.avionics_usd_per_kg * q;
    let int = c.interior_usd_per_pax * c.passengers * q;
    let e = c.escalation;
    let (eng_c, tool_c, mfg_c, qc_c) = (he * c.rate_engineering * e, ht * c.rate_tooling * e, hm * c.rate_manufacturing * e, hq * c.rate_quality * e);
    let (cd, cf, cm, eng_total, av, int) = (cd * e, cf * e, cm * e, eng_total * e, av * e, int * e);
    let total = eng_c + tool_c + mfg_c + qc_c + cd + cf + cm + eng_total + av + int;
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
        interiors: int,
        total,
        per_aircraft: total / q,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_check_eq_18_1_to_18_7() {
        let c = CostInputs { quantity: 100.0, flight_test_aircraft: 4.0, engine_cost: Some(0.0), ..Default::default() };
        let b = estimate(&c, 5000.0, 800.0, 0.0, true);
        let he = 5.18 * 5000f64.powf(0.777) * 800f64.powf(0.894) * 100f64.powf(0.163);
        assert!((b.engineering - he * 115.0).abs() < 1e-6 * b.engineering);
        let hm = 10.5 * 5000f64.powf(0.82) * 800f64.powf(0.484) * 100f64.powf(0.641);
        assert!((b.quality_control - 0.133 * hm * 108.0).abs() < 1e-6 * b.quality_control);
        let sum = b.engineering + b.tooling + b.manufacturing + b.quality_control + b.development_support + b.flight_test + b.materials;
        assert!((b.total - sum).abs() < 1e-6 * sum);
    }

    #[test]
    fn cost_grows_with_weight_and_quantity() {
        let c = CostInputs::default();
        let a = estimate(&c, 3000.0, 600.0, 1e5, false);
        assert!(estimate(&c, 4000.0, 600.0, 1e5, false).total > a.total);
        let big = CostInputs { quantity: 400.0, ..c };
        assert!(estimate(&big, 3000.0, 600.0, 1e5, false).total > a.total);
        assert!(estimate(&big, 3000.0, 600.0, 1e5, false).per_aircraft < estimate(&CostInputs::default(), 3000.0, 600.0, 1e5, false).per_aircraft * 1.3);
    }

    #[test]
    fn unknown_key_rejected() {
        assert!(toml::from_str::<CostInputs>("bogus = 1").is_err());
    }
}
