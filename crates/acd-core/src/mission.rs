//! Mission fuel-fraction analysis (Breguet) coupled to the wing loading through L/D.

use crate::atmosphere::isa;
use crate::constraints::Aero;
use crate::units::{Length, Sfc, Speed, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Segment {
    /// Start, taxi, takeoff, climb, descent, landing: a fixed W_end/W_start.
    Fixed { name: String, fraction: f64 },
    /// Breguet cruise: `W_end/W_start = exp(-R c / (V L/D))`.
    Cruise {
        name: String,
        range: Length,
        altitude: Length,
        mach: Option<f64>,
        speed: Option<Speed>,
        /// Thrust-specific fuel consumption (1/h). For propellers, give the equivalent value.
        sfc: Sfc,
    },
    /// Loiter at best endurance: `exp(-E c / (L/D)_max)`.
    Loiter {
        name: String,
        endurance: Time,
        sfc: Sfc,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct SegmentResult {
    pub name: String,
    pub fraction: f64,
    pub l_over_d: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MissionResult {
    pub segments: Vec<SegmentResult>,
    /// Product of the segment fractions.
    pub end_fraction: f64,
    /// Fuel fraction including reserves.
    pub fuel_fraction: f64,
}

/// `ws` is the takeoff wing loading in N/m2; `reserve` scales the burned fuel (1.06 = 6%).
pub fn fuel_fraction(segments: &[Segment], aero: &Aero, ws: f64, reserve: f64) -> MissionResult {
    let mut beta = 1.0;
    let mut out = Vec::new();
    for s in segments {
        let (name, frac, ld) = match s {
            Segment::Fixed { name, fraction } => (name.clone(), *fraction, None),
            Segment::Cruise {
                name,
                range,
                altitude,
                mach,
                speed,
                sfc,
            } => {
                let a = isa(altitude.0);
                let v = match (mach, speed) {
                    (Some(m), _) => m * a.sound_speed,
                    (None, Some(v)) => v.0,
                    _ => 0.0,
                };
                let q = 0.5 * a.density * v * v;
                let cl = beta * ws / q;
                let cd = aero.cd0 + aero.k1 * cl * cl + aero.k2 * cl;
                let ld = cl / cd;
                (name.clone(), (-range.0 * sfc.0 / (v * ld)).exp(), Some(ld))
            }
            Segment::Loiter {
                name,
                endurance,
                sfc,
            } => {
                let ld = 0.5 / (aero.cd0 * aero.k1).sqrt();
                (name.clone(), (-endurance.0 * sfc.0 / ld).exp(), Some(ld))
            }
        };
        beta *= frac;
        out.push(SegmentResult {
            name,
            fraction: frac,
            l_over_d: ld,
        });
    }
    MissionResult {
        segments: out,
        end_fraction: beta,
        fuel_fraction: reserve * (1.0 - beta),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Qty;

    #[test]
    fn breguet_matches_hand_calc() {
        let aero = Aero {
            cd0: 0.02,
            k1: 0.1,
            k2: 0.0,
            cl_max_clean: 1.4,
            cl_max_takeoff: 1.8,
            cl_max_landing: 2.2,
            delta_cd0_takeoff: 0.0,
        };
        let seg = vec![Segment::Cruise {
            name: "c".into(),
            range: Qty(1_000_000.0),
            altitude: Qty(0.0),
            mach: None,
            speed: Some(Qty(200.0)),
            sfc: Qty(1.0 / 3600.0),
        }];
        let r = fuel_fraction(&seg, &aero, 3000.0, 1.0);
        let q = 0.5 * 1.225 * 200.0 * 200.0;
        let cl = 3000.0 / q;
        let ld: f64 = cl / (0.02 + 0.1 * cl * cl);
        let expect = (-1_000_000.0 / 3600.0 / (200.0 * ld)).exp();
        assert!((r.end_fraction - expect).abs() < 1e-6);
    }

    #[test]
    fn loiter_uses_max_ld() {
        let aero = Aero {
            cd0: 0.02,
            k1: 0.08,
            k2: 0.0,
            cl_max_clean: 1.4,
            cl_max_takeoff: 1.8,
            cl_max_landing: 2.2,
            delta_cd0_takeoff: 0.0,
        };
        let seg = vec![Segment::Loiter {
            name: "l".into(),
            endurance: Qty(3600.0),
            sfc: Qty(0.8 / 3600.0),
        }];
        let r = fuel_fraction(&seg, &aero, 3000.0, 1.0);
        let ld = 0.5 / (0.02f64 * 0.08).sqrt();
        assert!((r.end_fraction - (-0.8 / ld).exp()).abs() < 1e-9);
    }
}
