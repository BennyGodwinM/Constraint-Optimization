//! Tier 2 component weight buildups (Class II), kept apart from the statistical empty-weight
//! fractions in [`crate::weights`].
//!
//! Each submodule is one published method and returns a [`Buildup`]: a list of named components
//! in pounds, grouped (structure, propulsion, systems, equipment). Equations are transcribed
//! from the books; the source and equation number of every line is in the code.
//!
//! * [`raymer_ga`]: Raymer, *Aircraft Design: A Conceptual Approach*, 6th ed., section 15.3.3,
//!   Eqs. 15.46 to 15.59 (general aviation).
//! * [`raymer_transport`]: section 15.3.2, Eqs. 15.25 to 15.45 (cargo/transport).
//! * [`raymer_fighter`]: section 15.3.1, Eqs. 15.1 to 15.24 (fighter/attack).
//! * [`nicolai`]: Nicolai and Carichner, *Fundamentals of Aircraft and Airship Design* Vol. 1, chapter 20,
//!   section 20.2.1 (Eqs. 20.1 to 20.68, conventional metal aircraft) and 20.2.2 (Eqs. 20.69 to 20.81,
//!   light utility aircraft).
//! * [`roskam_part5`]: Roskam, *Airplane Design Part V*, chapter 5, Eqs. 5.2 to 5.43 (structure weights
//!   for twin propeller, jet transport and fighter airplanes).
//! * [`torenbeek`]: Torenbeek, *Advanced Aircraft Design* (2013), chapter 8, Eqs. 8.1 to 8.10 (jet transport
//!   empty weight, SI inputs) and the closed-form thrust and fuel relations of section 8.5.

pub mod nicolai;
pub mod raymer_fighter;
pub mod raymer_ga;
pub mod raymer_transport;
pub mod roskam_part5;
pub mod torenbeek;

use serde::{Deserialize, Serialize};

/// Component group in the buildup report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Structure,
    Propulsion,
    Systems,
    Equipment,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub name: String,
    pub group: Group,
    /// Weight in pounds (the books' unit). Convert at the boundary.
    pub lb: f64,
    /// Equation reference, e.g. "Raymer Eq. 15.46".
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Buildup {
    pub method: String,
    pub components: Vec<Component>,
}

impl Buildup {
    pub fn new(method: &str) -> Self {
        Buildup { method: method.into(), components: Vec::new() }
    }

    pub fn push(&mut self, name: &str, group: Group, lb: f64, source: &str) {
        self.components.push(Component { name: name.into(), group, lb, source: source.into() });
    }

    pub fn total_lb(&self) -> f64 {
        self.components.iter().map(|c| c.lb).sum()
    }

    pub fn group_lb(&self, g: Group) -> f64 {
        self.components.iter().filter(|c| c.group == g).map(|c| c.lb).sum()
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.components.iter().find(|c| c.name == name).map(|c| c.lb)
    }
}
