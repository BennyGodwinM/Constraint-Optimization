//! Project file (TOML) definition.

use crate::constraints::{Aero, Constraint};
use crate::layout::{Layout, ResolvedLayout};
use crate::weights::WeightModel;
use crate::mission::Segment;
use crate::propulsion::Propulsion;
use crate::sizing::{Masses, Objective};
use crate::units::{UnitSystem, WingLoading};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sweep {
    pub ws_min: WingLoading,
    pub ws_max: WingLoading,
    #[serde(default = "d_n")]
    pub n_ws: usize,
    /// Upper end of the T/W (or P/W) axis for the surface. Default: 1.4x the largest requirement.
    pub loading_max: Option<f64>,
    #[serde(default = "d_nl")]
    pub n_loading: usize,
}
fn d_n() -> usize {
    400
}
fn d_nl() -> usize {
    120
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    #[serde(default)]
    pub units: UnitSystem,
    #[serde(default)]
    pub objective: Objective,
    /// Textbook formulation used by `solve` (default Mattingly).
    #[serde(default)]
    pub method: crate::methods::Method,
    pub aero: Aero,
    pub propulsion: Propulsion,
    pub masses: Masses,
    /// Weight model; default `simple` keeps the original closure.
    #[serde(default)]
    pub weight_model: WeightModel,
    /// The `[mdo]` section as written (read by the Python engine); kept so it survives a round trip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdo: Option<toml::Value>,
    /// Configuration layout (airframe arrangement and lift system); default conventional.
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub mission: Vec<Segment>,
    pub constraints: Vec<Constraint>,
    pub sweep: Sweep,
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("project file is not valid: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("invalid project: {0}")]
    Invalid(String),
}

/// The project with its layout applied: what the solver actually evaluates.
#[derive(Clone, Debug)]
pub struct Resolved {
    pub aero: Aero,
    /// User constraints followed by layout-generated constraints (STOL rolls).
    pub constraints: Vec<Constraint>,
    pub layout: ResolvedLayout,
}

impl Project {
    /// Apply the layout to the aero model and constraint list.
    pub fn resolve(&self) -> Resolved {
        let layout = self.layout.resolve(&self.propulsion);
        let mut constraints: Vec<Constraint> = self.constraints.iter().filter(|c| c.enabled).cloned().collect();
        constraints.extend(layout.extra_constraints.iter().cloned());
        Resolved { aero: layout.apply_aero(&self.aero), constraints, layout }
    }

    /// Cost inputs from `[mdo.cost]` (defaults when absent).
    pub fn cost_inputs(&self) -> Result<crate::cost::CostInputs, ProjectError> {
        match self.mdo.as_ref().and_then(|m| m.get("cost")) {
            Some(v) => v.clone().try_into().map_err(|e| ProjectError::Invalid(format!("[mdo.cost]: {e}"))),
            None => Ok(Default::default()),
        }
    }

    pub fn from_toml(text: &str) -> Result<Project, ProjectError> {
        // Top-level keys are checked by name; sections owned by other crates are allowed.
        if let Ok(toml::Value::Table(t)) = toml::from_str::<toml::Value>(text) {
            const KNOWN: &[&str] = &[
                "name", "units", "objective", "method", "aero", "propulsion", "masses", "weight_model",
                "layout", "mission", "constraints", "sweep", "mdo", "tools",
            ];
            if let Some(k) = t.keys().find(|k| !KNOWN.contains(&k.as_str())) {
                return Err(ProjectError::Invalid(format!("unknown top-level key `{k}` (expected one of: {})", KNOWN.join(", "))));
            }
        }
        let p: Project = toml::from_str(text)?;
        p.validate()?;
        Ok(p)
    }

    pub fn validate(&self) -> Result<(), ProjectError> {
        self.cost_inputs()?;
        let bad = |m: &str| Err(ProjectError::Invalid(m.to_string()));
        if !self.constraints.iter().any(|c| c.enabled) {
            return bad("at least one enabled constraint is required");
        }
        if self.sweep.ws_min.0 <= 0.0 || self.sweep.ws_max.0 <= self.sweep.ws_min.0 {
            return bad("sweep needs 0 < ws_min < ws_max");
        }
        if self.sweep.n_ws < 5 || self.sweep.n_loading < 5 {
            return bad("sweep grids need at least 5 points");
        }
        if self.aero.k1 <= 0.0 || self.aero.cd0 <= 0.0 {
            return bad("aero.cd0 and aero.k1 must be positive");
        }
        if !(self.masses.payload.0 > 0.0) {
            return bad("masses.payload must be positive");
        }
        if !(self.masses.engine_specific > 0.0) {
            return bad("masses.engine_specific must be positive");
        }
        if !(self.masses.fixed_fraction >= 0.0 && self.masses.fixed_fraction < 1.0) {
            return bad("masses.fixed_fraction must be in [0, 1)");
        }
        if !(self.aero.cl_max_clean > 0.0 && self.aero.cl_max_takeoff > 0.0 && self.aero.cl_max_landing > 0.0) {
            return bad("aero.cl_max_* values must be positive");
        }
        for sg in &self.mission {
            if let crate::mission::Segment::Cruise { name, mach: Some(m), .. } = sg {
                if !(*m > 0.0) {
                    return bad(&format!("mission segment '{name}' needs mach > 0"));
                }
            }
        }
        self.weight_model.validate().map_err(ProjectError::Invalid)?;
        self.layout.validate().map_err(ProjectError::Invalid)?;
        for c in &self.constraints {
            if c.beta <= 0.0 || c.beta > 1.2 {
                return bad(&format!("constraint '{}' has an unreasonable beta", c.name));
            }
        }
        Ok(())
    }
}
