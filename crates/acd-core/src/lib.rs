//! Aircraft constraint-diagram and sizing engine.
pub mod aero_buildup;
pub mod atmosphere;
pub mod component_weights;
pub mod constraints;
pub mod cost;
pub mod layout;
pub mod methods;
pub mod mission;
pub mod pareto;
pub mod project;
pub mod propulsion;
pub mod requirements;
pub mod report;
pub mod sizing;
pub mod solve;
pub mod library;
pub mod units;
pub mod weights;

pub use project::Project;
pub use methods::Method;
pub use solve::{solve, solve_methods, Solution};
