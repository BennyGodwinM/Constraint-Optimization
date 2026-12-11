//! Aircraft constraint-diagram and sizing engine.
pub mod atmosphere;
pub mod constraints;
pub mod methods;
pub mod mission;
pub mod project;
pub mod propulsion;
pub mod report;
pub mod sizing;
pub mod solve;
pub mod library;
pub mod units;

pub use project::Project;
pub use methods::Method;
pub use solve::{solve, solve_methods, Solution};
