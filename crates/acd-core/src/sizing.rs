//! Closed-form takeoff-weight sizing used for the weight surface over (W/S, T/W).
//!
//! Empty weight is modelled by components that depend on the design point:
//!
//! ```text
//! W0 = (W_payload + W_crew) / (1 - f_fuel(W/S) - f_fixed - cw g/(W/S) - (T/W)/(T/W)_engine)
//! ```
//!
//! * `cw` is wing structural mass per unit area (kg/m2),
//! * `(T/W)_engine` is the installed engine thrust-to-weight (or power-to-weight for
//!   propellers, in W/N),
//! * `f_fixed` lumps everything else that scales with W0 (fuselage, systems, tails).
//!
//! These are placeholders that the user calibrates; the statistical Raymer/Roskam/Torenbeek
//! empty-weight methods plug in through the same interface later.

use crate::atmosphere::G0;
use crate::mission::{fuel_fraction, MissionResult, Segment};
use crate::constraints::Aero;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Masses {
    /// Payload plus crew (kg), carried the whole mission.
    pub payload: crate::units::Mass,
    #[serde(default = "d_fixed")]
    pub fixed_fraction: f64,
    #[serde(default = "d_cw")]
    pub wing_mass_per_area: f64,
    #[serde(default = "d_eng")]
    pub engine_specific: f64,
    #[serde(default = "d_res")]
    pub fuel_reserve_factor: f64,
}
fn d_fixed() -> f64 {
    0.25
}
fn d_cw() -> f64 {
    35.0
}
fn d_eng() -> f64 {
    7.0
}
fn d_res() -> f64 {
    1.06
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Objective {
    #[default]
    TakeoffWeight,
    EmptyWeight,
    FuelWeight,
}

impl Objective {
    pub fn label(self) -> &'static str {
        match self {
            Objective::TakeoffWeight => "takeoff weight",
            Objective::EmptyWeight => "empty weight",
            Objective::FuelWeight => "fuel weight",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Sized {
    /// Takeoff mass (kg).
    pub w0: f64,
    pub payload: f64,
    pub fuel: f64,
    pub wing: f64,
    pub engine: f64,
    pub fixed: f64,
    pub empty: f64,
    pub mission: MissionResult,
}

impl Sized {
    pub fn objective(&self, o: Objective) -> f64 {
        match o {
            Objective::TakeoffWeight => self.w0,
            Objective::EmptyWeight => self.empty,
            Objective::FuelWeight => self.fuel,
        }
    }
}

/// Size the aircraft at `(ws [N/m2], loading)`; `None` if the weight closure diverges.
pub fn size(masses: &Masses, segments: &[Segment], aero: &Aero, ws: f64, loading: f64) -> Option<Sized> {
    let mission = fuel_fraction(segments, aero, ws, masses.fuel_reserve_factor);
    let wing_frac = masses.wing_mass_per_area * G0 / ws;
    let engine_frac = loading / masses.engine_specific;
    let denom = 1.0 - mission.fuel_fraction - masses.fixed_fraction - wing_frac - engine_frac;
    if !(denom > 0.02) {
        return None;
    }
    let w0 = masses.payload.0 / denom;
    let fuel = w0 * mission.fuel_fraction;
    let wing = w0 * wing_frac;
    let engine = w0 * engine_frac;
    let fixed = w0 * masses.fixed_fraction;
    Some(Sized { w0, payload: masses.payload.0, fuel, wing, engine, fixed, empty: wing + engine + fixed, mission })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Qty;

    #[test]
    fn weights_sum_to_takeoff() {
        let m = Masses { payload: Qty(1500.0), fixed_fraction: 0.25, wing_mass_per_area: 35.0, engine_specific: 7.0, fuel_reserve_factor: 1.06 };
        let aero = Aero { cd0: 0.02, k1: 0.1, k2: 0.0, cl_max_clean: 1.4, cl_max_takeoff: 1.8, cl_max_landing: 2.2, delta_cd0_takeoff: 0.0 };
        let seg = vec![Segment::Fixed { name: "f".into(), fraction: 0.95 }];
        let s = size(&m, &seg, &aero, 3500.0, 0.8).unwrap();
        assert!((s.payload + s.fuel + s.empty - s.w0).abs() < 1e-6);
    }

    #[test]
    fn diverges_for_absurd_engine() {
        let m = Masses { payload: Qty(1500.0), fixed_fraction: 0.25, wing_mass_per_area: 35.0, engine_specific: 7.0, fuel_reserve_factor: 1.06 };
        let aero = Aero { cd0: 0.02, k1: 0.1, k2: 0.0, cl_max_clean: 1.4, cl_max_takeoff: 1.8, cl_max_landing: 2.2, delta_cd0_takeoff: 0.0 };
        assert!(size(&m, &[], &aero, 3500.0, 10.0).is_none());
    }
}
