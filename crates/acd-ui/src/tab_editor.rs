//! Project and preset editor tab. Owned by the editor developer.
//!
//! Unlike the other tabs it edits the project, so it receives `&mut Project` and returns whether
//! anything changed (the shell then re-solves).

use acd_core::Project;
use eframe::egui;

#[derive(Default)]
pub struct State {}

pub fn show(_state: &mut State, ui: &mut egui::Ui, _project: &mut Project, _units: acd_core::units::UnitSystem) -> bool {
    ui.label("Editor: not implemented yet");
    false
}
