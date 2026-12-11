//! Constraint library and the "master equation".
//!
//! Thrust-loading constraints solve, per Mattingly / Nicolai,
//!
//! ```text
//! T_SL/W_TO = (beta/alpha) * [ q/w * ( K1 (n w/q)^2 + K2 (n w/q) + CD0 + CDR ) + Ps/V ]
//! ```
//!
//! with `w = beta * W_TO/S` the current wing loading. Wing-loading constraints (stall,
//! landing) give an upper limit on `W_TO/S`. Propeller aircraft convert the thrust
//! loading to power loading with `P/W = (T/W) V / eta`.

use crate::atmosphere::{isa, G0};
use crate::propulsion::Propulsion;
use crate::units::{Length, Speed};
use serde::{Deserialize, Serialize};

/// Aerodynamic model: parabolic polar `CD = CD0 + K1 CL^2 + K2 CL`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Aero {
    pub cd0: f64,
    pub k1: f64,
    #[serde(default)]
    pub k2: f64,
    pub cl_max_clean: f64,
    pub cl_max_takeoff: f64,
    pub cl_max_landing: f64,
    /// Extra zero-lift drag in the takeoff configuration (flaps, gear).
    #[serde(default)]
    pub delta_cd0_takeoff: f64,
}

/// Flap configuration used by a stall-speed constraint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StallConfig {
    #[default]
    Clean,
    Takeoff,
    Landing,
}

impl StallConfig {
    fn is_clean(&self) -> bool {
        *self == StallConfig::Clean
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ConstraintKind {
    /// Steady level flight at constant speed.
    Cruise { altitude: Length, mach: Option<f64>, speed: Option<Speed> },
    /// Sustained turn at load factor `n`.
    Turn { altitude: Length, mach: Option<f64>, speed: Option<Speed>, n: f64 },
    /// Climb at a given rate of climb (m/s, or "1000 ft/min").
    Climb { altitude: Length, mach: Option<f64>, speed: Option<Speed>, rate: Speed },
    /// Specific excess power `Ps` at load factor `n` (dh/dt + d(V^2/2g)/dt).
    SpecificExcessPower {
        altitude: Length,
        mach: Option<f64>,
        speed: Option<Speed>,
        n: f64,
        ps: Speed,
    },
    /// Takeoff ground roll.
    TakeoffRoll {
        altitude: Length,
        distance: Length,
        #[serde(default = "default_mu")]
        mu: f64,
        #[serde(default = "default_klo")]
        liftoff_speed_factor: f64,
        /// Rotation time (s); the rotation distance is `t_R * V_TO`.
        #[serde(default = "default_tr")]
        rotation_time: f64,
    },
    /// Landing ground roll. Limits wing loading.
    LandingRoll {
        altitude: Length,
        distance: Length,
        /// Average deceleration in g.
        #[serde(default = "default_decel")]
        decel_g: f64,
        #[serde(default = "default_vapp")]
        touchdown_speed_factor: f64,
    },
    /// Stall speed limit. Limits wing loading.
    Stall {
        altitude: Length,
        speed: Speed,
        /// Which CLmax applies: clean (default), takeoff or landing flaps.
        #[serde(default, skip_serializing_if = "StallConfig::is_clean")]
        configuration: StallConfig,
    },
}

fn default_mu() -> f64 {
    0.04
}
fn default_klo() -> f64 {
    1.2
}
fn default_tr() -> f64 {
    3.0
}
fn default_decel() -> f64 {
    0.4
}
fn default_vapp() -> f64 {
    1.15
}
fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Constraint {
    pub name: String,
    #[serde(flatten)]
    pub kind: ConstraintKind,
    /// Weight fraction W/W_TO for this condition.
    #[serde(default = "one")]
    pub beta: f64,
    /// Additional drag coefficient (stores, gear, trim).
    #[serde(default)]
    pub cdr: f64,
    /// Disabled constraints are kept in the project but ignored by `Project::resolve` and the solver.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}
fn is_true(b: &bool) -> bool {
    *b
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Limit {
    /// Needs at least this thrust (or power) loading at the given wing loading.
    Loading(f64),
    /// Wing loading must not exceed this value (N/m2).
    MaxWingLoading(f64),
    /// Condition is unreachable at this wing loading (e.g. CL beyond CLmax).
    Impossible,
}

fn mach_speed(h: f64, mach: Option<f64>, speed: Option<Speed>) -> (f64, f64) {
    let a = isa(h);
    match (mach, speed) {
        (Some(m), _) => (m, m * a.sound_speed),
        (None, Some(v)) => (v.0 / a.sound_speed, v.0),
        (None, None) => (0.0, 0.0),
    }
}

/// Thrust-to-current-weight needed by the aerodynamics: `q/w (...) + Ps/V`.
#[allow(clippy::too_many_arguments)]
pub fn thrust_to_weight_inst(
    aero: &Aero,
    q: f64,
    v: f64,
    w: f64,
    n: f64,
    ps: f64,
    cd_extra: f64,
) -> f64 {
    let cl = n * w / q;
    q / w * (aero.k1 * cl * cl + aero.k2 * cl + aero.cd0 + cd_extra) + ps / v
}

impl Constraint {
    /// True for constraints that cap wing loading (stall, landing roll) rather than set a thrust loading.
    pub fn is_wing_loading_limit(&self) -> bool {
        matches!(self.kind, ConstraintKind::Stall { .. } | ConstraintKind::LandingRoll { .. })
    }

    /// Evaluate at takeoff wing loading `ws` (N/m2).
    pub fn evaluate(&self, aero: &Aero, prop: &Propulsion, ws: f64) -> Limit {
        let w = self.beta * ws;
        let (h, m, v, n, ps, cl_cap) = match &self.kind {
            ConstraintKind::Cruise { altitude, mach, speed } => {
                let (m, v) = mach_speed(altitude.0, *mach, *speed);
                (altitude.0, m, v, 1.0, 0.0, aero.cl_max_clean)
            }
            ConstraintKind::Turn { altitude, mach, speed, n } => {
                let (m, v) = mach_speed(altitude.0, *mach, *speed);
                (altitude.0, m, v, *n, 0.0, aero.cl_max_clean)
            }
            ConstraintKind::Climb { altitude, mach, speed, rate } => {
                let (m, v) = mach_speed(altitude.0, *mach, *speed);
                (altitude.0, m, v, 1.0, rate.0, aero.cl_max_clean)
            }
            ConstraintKind::SpecificExcessPower { altitude, mach, speed, n, ps } => {
                let (m, v) = mach_speed(altitude.0, *mach, *speed);
                (altitude.0, m, v, *n, ps.0, aero.cl_max_clean)
            }
            ConstraintKind::Stall { altitude, speed, configuration } => {
                let rho = isa(altitude.0).density;
                let cl_max = match configuration {
                    StallConfig::Clean => aero.cl_max_clean,
                    StallConfig::Takeoff => aero.cl_max_takeoff,
                    StallConfig::Landing => aero.cl_max_landing,
                };
                return Limit::MaxWingLoading(0.5 * rho * speed.0 * speed.0 * cl_max / self.beta);
            }
            ConstraintKind::LandingRoll { altitude, distance, decel_g, touchdown_speed_factor } => {
                let rho = isa(altitude.0).density;
                let v_td = (2.0 * decel_g * G0 * distance.0).sqrt();
                let v_s = v_td / touchdown_speed_factor;
                return Limit::MaxWingLoading(0.5 * rho * v_s * v_s * aero.cl_max_landing / self.beta);
            }
            ConstraintKind::TakeoffRoll { altitude, distance, mu, liftoff_speed_factor, rotation_time } => {
                // Mattingly, Heiser and Pratt, Aircraft Engine Design 2e, Case 6, Eqs. (2.23) to (2.26):
                // S_TO = S_G + S_R, S_R = t_R V_TO, and the integrated ground roll
                //   S_G = beta (W/S) / (rho g psi) ln{ 1 / (1 - psi k^2 beta / (CLmax (alpha T/W - beta mu))) }
                // with psi = CD + CDR - mu CL, CD evaluated at CL = CLmax / k^2.
                // alpha is evaluated at 0.7 V_TO (a representative mean, as the book assumes a constant value).
                let a = isa(altitude.0);
                let k = *liftoff_speed_factor;
                let v_s = (2.0 * w / (a.density * aero.cl_max_takeoff)).sqrt();
                let v_to = k * v_s;
                let s_g = distance.0 - rotation_time * v_to;
                if s_g <= 0.0 {
                    return Limit::Impossible;
                }
                let cl = aero.cl_max_takeoff / (k * k);
                let psi = aero.cd0 + aero.delta_cd0_takeoff + self.cdr + aero.k1 * cl * cl + aero.k2 * cl - mu * cl;
                let x = psi * k * k * self.beta / aero.cl_max_takeoff;
                let e = s_g * a.density * G0 * psi / w;
                // A = alpha T/W - beta mu; the psi -> 0 limit is the thrust-only roll (Case 5).
                let big_a = if e.abs() < 1e-9 {
                    self.beta * v_to * v_to / (2.0 * G0 * s_g)
                } else {
                    x / -(-e).exp_m1()
                };
                let m = 0.7 * v_to / a.sound_speed;
                return finish(prop, self.beta, altitude.0, m, 0.7 * v_to, big_a / self.beta + mu);
            }
        };
        let q = 0.5 * isa(h).density * v * v;
        if n * w / q > cl_cap {
            return Limit::Impossible;
        }
        let t_w = thrust_to_weight_inst(aero, q, v, w, n, ps, self.cdr);
        finish(prop, self.beta, h, m, v, t_w)
    }
}

pub(crate) fn finish(prop: &Propulsion, beta: f64, h: f64, m: f64, v: f64, t_w: f64) -> Limit {
    let alpha = prop.alpha(h, m);
    if alpha <= 0.0 {
        return Limit::Impossible;
    }
    let t_sl = beta / alpha * t_w;
    match prop {
        Propulsion::Propeller { eta, .. } => Limit::Loading(t_sl * v / eta),
        _ => Limit::Loading(t_sl),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Boundary {
    /// Required loading (T/W or P/W); `None` if some constraint is impossible at this `ws`.
    pub required: Option<f64>,
    pub driver: Option<String>,
    pub per_constraint: Vec<(String, Option<f64>)>,
}

/// Wing-loading ceiling from all `MaxWingLoading` constraints (`None` limit = infinite).
pub fn max_wing_loading(constraints: &[Constraint], aero: &Aero, prop: &Propulsion) -> (f64, Option<String>) {
    let mut best = (f64::INFINITY, None);
    for c in constraints {
        if let Limit::MaxWingLoading(w) = c.evaluate(aero, prop, 1.0) {
            if w < best.0 {
                best = (w, Some(c.name.clone()));
            }
        }
    }
    best
}

pub fn boundary(constraints: &[Constraint], aero: &Aero, prop: &Propulsion, ws: f64) -> Boundary {
    let mut req: Option<f64> = Some(0.0);
    let mut driver = None;
    let mut per = Vec::new();
    for c in constraints {
        match c.evaluate(aero, prop, ws) {
            Limit::Loading(t) => {
                per.push((c.name.clone(), Some(t)));
                if let Some(r) = req {
                    if t > r {
                        req = Some(t);
                        driver = Some(c.name.clone());
                    }
                }
            }
            Limit::Impossible => {
                per.push((c.name.clone(), None));
                req = None;
            }
            Limit::MaxWingLoading(_) => {}
        }
    }
    Boundary { required: req, driver, per_constraint: per }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Qty;

    fn aero() -> Aero {
        Aero { cd0: 0.02, k1: 0.12, k2: 0.0, cl_max_clean: 1.4, cl_max_takeoff: 1.8, cl_max_landing: 2.2, delta_cd0_takeoff: 0.01 }
    }
    fn cruise() -> Constraint {
        Constraint {
            name: "cruise".into(),
            kind: ConstraintKind::Cruise { altitude: Qty(10_000.0), mach: Some(0.8), speed: None },
            beta: 1.0,
            cdr: 0.0,
            enabled: true,
        }
    }

    /// For level flight the minimum thrust loading is 2 sqrt(K CD0) and occurs where the
    /// induced and parasite drag terms are equal.
    #[test]
    fn cruise_minimum_matches_theory() {
        let a = aero();
        let p = Propulsion::HighBypass { throttle_ratio: 1.07 };
        let alt = isa(10_000.0);
        let v = 0.8 * alt.sound_speed;
        let q = 0.5 * alt.density * v * v;
        let ws_opt = q * (a.cd0 / a.k1).sqrt();
        let c = cruise();
        let alpha = p.alpha(10_000.0, 0.8);
        let Limit::Loading(t) = c.evaluate(&a, &p, ws_opt) else { panic!() };
        let expect = 2.0 * (a.k1 * a.cd0).sqrt() / alpha;
        assert!((t - expect).abs() / expect < 1e-9);
        for f in [0.7, 1.4] {
            let Limit::Loading(o) = c.evaluate(&a, &p, ws_opt * f) else { panic!() };
            assert!(o > t);
        }
    }

    #[test]
    fn stall_limit_scales_with_speed_squared() {
        let a = aero();
        let p = Propulsion::HighBypass { throttle_ratio: 1.07 };
        let mk = |v: f64| Constraint {
            name: "s".into(),
            kind: ConstraintKind::Stall { altitude: Qty(0.0), speed: Qty(v), configuration: StallConfig::Clean },
            beta: 1.0,
            cdr: 0.0,
            enabled: true,
        };
        let Limit::MaxWingLoading(a1) = mk(50.0).evaluate(&a, &p, 1.0) else { panic!() };
        let Limit::MaxWingLoading(a2) = mk(100.0).evaluate(&a, &p, 1.0) else { panic!() };
        assert!((a2 / a1 - 4.0).abs() < 1e-9);
        assert!((a1 - 0.5 * 1.225 * 2500.0 * 1.4).abs() < 1.0);
    }

    #[test]
    fn takeoff_needs_more_thrust_for_shorter_runs() {
        let a = aero();
        let p = Propulsion::LowBypassMax { throttle_ratio: 1.0 };
        let mk = |d: f64| Constraint {
            name: "to".into(),
            kind: ConstraintKind::TakeoffRoll { altitude: Qty(0.0), distance: Qty(d), mu: 0.04, liftoff_speed_factor: 1.2, rotation_time: 3.0 },
            beta: 1.0,
            cdr: 0.0,
            enabled: true,
        };
        let Limit::Loading(short) = mk(300.0).evaluate(&a, &p, 4000.0) else { panic!() };
        let Limit::Loading(long) = mk(600.0).evaluate(&a, &p, 4000.0) else { panic!() };
        assert!(short > long);
    }

    /// Independent check of the closed-form inversion: integrate V dV/ds numerically with the
    /// returned thrust loading and recover the requested ground roll.
    #[test]
    fn takeoff_roll_inversion_matches_numeric_integration() {
        let a = aero();
        let p = Propulsion::LowBypassMax { throttle_ratio: 1.0 };
        let (ws, dist, mu, k, t_r) = (3500.0, 450.0, 0.05, 1.2, 3.0);
        let c = Constraint {
            name: "to".into(),
            kind: ConstraintKind::TakeoffRoll { altitude: Qty(0.0), distance: Qty(dist), mu, liftoff_speed_factor: k, rotation_time: t_r },
            beta: 1.0,
            cdr: 0.0,
            enabled: true,
        };
        let Limit::Loading(t_sl) = c.evaluate(&a, &p, ws) else { panic!() };
        let atm = isa(0.0);
        let v_s = (2.0 * ws / (atm.density * a.cl_max_takeoff)).sqrt();
        let v_to = k * v_s;
        let alpha = p.alpha(0.0, 0.7 * v_to / atm.sound_speed);
        let cl = a.cl_max_takeoff / (k * k);
        let psi = a.cd0 + a.delta_cd0_takeoff + a.k1 * cl * cl - mu * cl;
        let (mut v, mut s) = (0.0_f64, 0.0_f64);
        let n = 200_000;
        let dv = v_to / n as f64;
        for _ in 0..n {
            let vm = v + 0.5 * dv;
            let accel = G0 * (alpha * t_sl - mu - psi * 0.5 * atm.density * vm * vm / ws);
            s += vm * dv / accel;
            v += dv;
        }
        assert!((s + t_r * v_to - dist).abs() < 0.5, "s_G + s_R = {}", s + t_r * v_to);
    }

    #[test]
    fn stall_configuration_selects_cl_max() {
        let a = aero();
        let p = Propulsion::HighBypass { throttle_ratio: 1.07 };
        let mk = |cfg| Constraint {
            name: "s".into(),
            kind: ConstraintKind::Stall { altitude: Qty(0.0), speed: Qty(60.0), configuration: cfg },
            beta: 1.0,
            cdr: 0.0,
            enabled: true,
        };
        let w = |cfg| match mk(cfg).evaluate(&a, &p, 1.0) {
            Limit::MaxWingLoading(w) => w,
            _ => panic!(),
        };
        assert!((w(StallConfig::Landing) / w(StallConfig::Clean) - a.cl_max_landing / a.cl_max_clean).abs() < 1e-12);
        assert!((w(StallConfig::Takeoff) / w(StallConfig::Clean) - a.cl_max_takeoff / a.cl_max_clean).abs() < 1e-12);
    }
}
