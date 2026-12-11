//! Loftin (1980) statistical preliminary sizing, as reproduced in Scholz, *Aircraft Design*,
//! HAW Hamburg, ch. 5 "Preliminary Sizing" (Sections 5.1 and 5.2, Eqs. 5.2, 5.5, 5.6, 5.10).
//! The constants are the book's regressions for jet aircraft; SI throughout.

use crate::atmosphere::G0;
#[cfg(test)]
const RHO0: f64 = 1.225;
use crate::constraints::{Aero, Constraint, ConstraintKind, Limit};
use crate::propulsion::Propulsion;

/// `k_APP = 1.70 m^0.5/s` in `V_APP = k_APP sqrt(s_LFL)`, Eq. (5.2).
pub const K_APP: f64 = 1.70;
/// `k_L = 0.107 kg/m^3`, Eq. (5.5).
pub const K_L: f64 = 0.107;
/// `k_TO = 2.34 m^3/kg`, Eq. (5.10).
pub const K_TO: f64 = 2.34;

/// Eq. (5.5)/(5.6): `m_MTO/S_W = k_L sigma CLmax,L s_LFL / (m_ML/m_MTO)`, returned as W/S (N/m2).
pub fn landing_wing_loading(sigma: f64, cl_max_l: f64, s_lfl: f64, ml_over_mto: f64) -> f64 {
    K_L * sigma * cl_max_l * s_lfl / ml_over_mto * G0
}

/// Eq. (5.10): `T_TO/(m g) = k_TO (m/S) / (s_TOFL sigma CLmax,TO)`, with `m/S = (W/S)/g`.
pub fn takeoff_thrust_loading(sigma: f64, cl_max_to: f64, s_tofl: f64, ws: f64) -> f64 {
    K_TO * (ws / G0) / (s_tofl * sigma * cl_max_to)
}

pub fn evaluate(c: &Constraint, aero: &Aero, prop: &Propulsion, ws: f64) -> Option<Limit> {
    match &c.kind {
        ConstraintKind::LandingRoll {
            altitude, distance, ..
        } => {
            let sigma = c.atmosphere(altitude.0).sigma;
            // beta is the landing-to-takeoff mass ratio m_ML/m_MTO (Tables 5.2, 5.3).
            Some(Limit::MaxWingLoading(landing_wing_loading(
                sigma,
                aero.cl_max_landing,
                distance.0,
                c.beta,
            )))
        }
        ConstraintKind::TakeoffRoll {
            altitude, distance, ..
        } => {
            if matches!(prop, Propulsion::Propeller { .. }) {
                return None; // the regression is for jets
            }
            let sigma = c.atmosphere(altitude.0).sigma;
            Some(Limit::Loading(takeoff_thrust_loading(
                sigma,
                aero.cl_max_takeoff,
                distance.0,
                c.beta * ws,
            )))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_hand_calculation() {
        // sigma 1, CL 2.5, LFL 1500 m, mML/mMTO 0.9 -> 0.107*2.5*1500/0.9 = 445.83 kg/m2
        let w = landing_wing_loading(1.0, 2.5, 1500.0, 0.9);
        assert!((w / G0 - 445.8333).abs() < 1e-3);
    }

    #[test]
    fn landing_is_consistent_with_eq_5_2_and_5_3() {
        // k_L = K_APP^2 / (2 * 1.3^2 ... ) is not asserted; instead check Eq. (5.3) with V_S = V_APP/1.3.
        let (sigma, cl, s) = (1.0, 2.5, 1500.0);
        let v_app = K_APP * f64::sqrt(s);
        let m_s = 0.5 * RHO0 * (v_app / 1.3_f64).powi(2) * cl / G0;
        let k = landing_wing_loading(sigma, cl, s, 1.0) / G0;
        assert!((m_s - k).abs() / k < 0.06, "{m_s} vs {k}");
    }

    #[test]
    fn takeoff_hand_calculation() {
        // ws = 6000 N/m2 -> 611.6 kg/m2; 2.34*611.6/(2000*1*2.0) = 0.3578
        let t = takeoff_thrust_loading(1.0, 2.0, 2000.0, 6000.0);
        assert!((t - 2.34 * (6000.0 / G0) / 4000.0).abs() < 1e-12);
        assert!((t - 0.3578).abs() < 1e-3);
    }
}
