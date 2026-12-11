//! Method overlays: the same project evaluated under several textbook formulations.
//!
//! [`Method::Mattingly`] is the master-equation implementation in [`crate::constraints`] and is
//! bit-identical to the original behaviour. The other methods override only the constraint kinds
//! for which their source defines a closed-form expression and fall back to the Mattingly
//! master equation for the rest (cruise, turn, climb, Ps), so every method yields a complete
//! diagram. See `docs/research-brief.md` for the equation numbers and the differences.
//!
//! No coefficient from a book is written from memory; Raymer's takeoff lines are digitised from Fig. 5.4
//! (see `raymer.rs`) and Roskam's are the printed Part I equations (see `roskam.rs`).

pub mod loftin;
pub mod nicolai;
pub mod raymer;
pub mod roskam;
pub mod torenbeek;

use crate::constraints::{Aero, Boundary, Constraint, Limit};
use crate::propulsion::Propulsion;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// Mattingly, Heiser & Pratt, Aircraft Engine Design 2e, master equation (default).
    #[default]
    Mattingly,
    /// Torenbeek, Advanced Aircraft Design (2013), ch. 9.
    Torenbeek,
    /// Loftin (1980) statistical sizing as presented in Scholz, Aircraft Design (HAW Hamburg), ch. 5.
    Loftin,
    /// Raymer, Aircraft Design: A Conceptual Approach (6th ed.), ch. 5.
    Raymer,
    /// Nicolai and Carichner, Fundamentals of Aircraft and Airship Design Vol. 1, ch. 6.
    Nicolai,
    /// Roskam, Airplane Design Part I, ch. 3 (FAR 23 and FAR 25 takeoff and landing correlations).
    Roskam,
}

impl Method {
    pub const ALL: [Method; 6] = [
        Method::Mattingly,
        Method::Torenbeek,
        Method::Loftin,
        Method::Raymer,
        Method::Nicolai,
        Method::Roskam,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Method::Mattingly => "Mattingly",
            Method::Torenbeek => "Torenbeek",
            Method::Loftin => "Loftin / Scholz",
            Method::Raymer => "Raymer",
            Method::Nicolai => "Nicolai",
            Method::Roskam => "Roskam",
        }
    }

    pub fn citation(self) -> &'static str {
        match self {
            Method::Mattingly => "Mattingly, Heiser & Pratt, Aircraft Engine Design, 2nd ed., ch. 2",
            Method::Torenbeek => "Torenbeek, Advanced Aircraft Design, Wiley 2013, ch. 9",
            Method::Loftin => "Loftin 1980 via Scholz, Aircraft Design, HAW Hamburg, ch. 5",
            Method::Nicolai => "Nicolai & Carichner, Fundamentals of Aircraft and Airship Design Vol. 1, ch. 6 (Eqs. 6.3, 6.5)",
            Method::Raymer => "Raymer, Aircraft Design: A Conceptual Approach, 6th ed., ch. 5 (takeoff curves digitised from Fig. 5.4)",
            Method::Roskam => "Roskam, Airplane Design Part I, ch. 3 (Eqs. 3.2 to 3.8, 3.14, 3.16)",
        }
    }
}

/// Evaluate one constraint under `method` at takeoff wing loading `ws` (N/m2).
pub fn evaluate(method: Method, c: &Constraint, aero: &Aero, prop: &Propulsion, ws: f64) -> Limit {
    let over = match method {
        Method::Mattingly => None,
        Method::Torenbeek => torenbeek::evaluate(c, aero, prop, ws),
        Method::Loftin => loftin::evaluate(c, aero, prop, ws),
        Method::Raymer => raymer::evaluate(c, aero, prop, ws),
        Method::Nicolai => nicolai::evaluate(c, aero, prop, ws),
        Method::Roskam => roskam::evaluate(c, aero, prop, ws),
    };
    match over.unwrap_or_else(|| c.evaluate(aero, prop, ws)) {
        // Less available thrust (part throttle or an engine out) raises the required sea-level loading.
        Limit::Loading(l) => Limit::Loading(l / c.thrust_available_factor()),
        other => other,
    }
}

/// Method-aware version of [`crate::constraints::max_wing_loading`].
pub fn max_wing_loading(
    method: Method,
    cs: &[Constraint],
    aero: &Aero,
    prop: &Propulsion,
) -> (f64, Option<String>) {
    let mut best = (f64::INFINITY, None);
    for c in cs {
        if let Limit::MaxWingLoading(w) = evaluate(method, c, aero, prop, 1.0) {
            if w < best.0 {
                best = (w, Some(c.name.clone()));
            }
        }
    }
    best
}

/// Method-aware version of [`crate::constraints::boundary`].
pub fn boundary(
    method: Method,
    cs: &[Constraint],
    aero: &Aero,
    prop: &Propulsion,
    ws: f64,
) -> Boundary {
    let mut req: Option<f64> = Some(0.0);
    let mut driver = None;
    let mut per = Vec::new();
    for c in cs {
        match evaluate(method, c, aero, prop, ws) {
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
    Boundary {
        required: req,
        driver,
        per_constraint: per,
    }
}
