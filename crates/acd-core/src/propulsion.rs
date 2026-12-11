//! Propulsion lapse models.
//!
//! The lapse `alpha` is installed thrust (or power) at flight conditions divided by the
//! sea-level static value. Models follow the forms used in Mattingly, Heiser & Pratt,
//! *Aircraft Engine Design* / Mattingly, *Elements of Propulsion*.
//!
//! NOTE: the low-bypass coefficients below were written from memory and are flagged
//! `VERIFY` until checked against the source book (see docs/research-brief.md).

use crate::atmosphere::isa;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Propulsion {
    /// High-bypass turbofan (thrust-based).
    HighBypass {
        #[serde(default = "tr_hb")]
        throttle_ratio: f64,
    },
    /// Low-bypass turbofan, dry / military power (thrust-based). VERIFY coefficients.
    LowBypassDry {
        #[serde(default = "tr_lb")]
        throttle_ratio: f64,
    },
    /// Low-bypass turbofan with afterburner at maximum power (thrust-based). VERIFY.
    LowBypassMax {
        #[serde(default = "tr_lb")]
        throttle_ratio: f64,
    },
    /// Propeller: the sizing axis becomes power loading P/W.
    Propeller {
        #[serde(default = "eta_default")]
        eta: f64,
        #[serde(default)]
        lapse: PropLapse,
    },
}

fn tr_hb() -> f64 {
    1.07
}
fn tr_lb() -> f64 {
    1.0
}
fn eta_default() -> f64 {
    0.8
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PropLapse {
    /// Naturally aspirated piston: sigma - (1 - sigma)/7.55.
    #[default]
    Piston,
    /// Power proportional to total-pressure ratio (simple turboprop estimate).
    PressureRatio,
}

impl Propulsion {
    pub fn is_propeller(&self) -> bool {
        matches!(self, Propulsion::Propeller { .. })
    }

    /// Name of the sizing axis.
    pub fn axis_label(&self) -> &'static str {
        if self.is_propeller() {
            "P/W (W/N)"
        } else {
            "T/W"
        }
    }

    /// Lapse at altitude `h` (m) and Mach `m`.
    pub fn alpha(&self, h: f64, m: f64) -> f64 {
        let a = isa(h);
        let ram = 1.0 + 0.2 * m * m;
        let theta0 = a.theta * ram;
        let delta0 = a.delta * ram.powf(3.5);
        match self {
            Propulsion::HighBypass { throttle_ratio: tr } => {
                let base = 1.0 - 0.49 * m.sqrt();
                if theta0 <= *tr {
                    delta0 * base
                } else {
                    delta0 * (base - 3.0 * (theta0 - tr) / (1.5 + m))
                }
            }
            Propulsion::LowBypassDry { throttle_ratio: tr } => {
                if theta0 <= *tr {
                    0.6 * delta0
                } else {
                    0.6 * delta0 * (1.0 - 3.8 * (theta0 - tr) / theta0)
                }
            }
            Propulsion::LowBypassMax { throttle_ratio: tr } => {
                if theta0 <= *tr {
                    delta0
                } else {
                    delta0 * (1.0 - 3.5 * (theta0 - tr) / theta0)
                }
            }
            Propulsion::Propeller { lapse, .. } => match lapse {
                PropLapse::Piston => a.sigma - (1.0 - a.sigma) / 7.55,
                PropLapse::PressureRatio => delta0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sea_level_static_is_unity_for_max_power() {
        let p = Propulsion::LowBypassMax { throttle_ratio: 1.0 };
        assert!((p.alpha(0.0, 0.0) - 1.0).abs() < 1e-12);
        let h = Propulsion::HighBypass { throttle_ratio: 1.07 };
        assert!((h.alpha(0.0, 0.0) - 1.0).abs() < 1e-12);
    }
    #[test]
    fn thrust_falls_with_altitude() {
        let h = Propulsion::HighBypass { throttle_ratio: 1.07 };
        assert!(h.alpha(11_000.0, 0.8) < h.alpha(0.0, 0.8));
        assert!(h.alpha(11_000.0, 0.8) > 0.0);
    }
}
