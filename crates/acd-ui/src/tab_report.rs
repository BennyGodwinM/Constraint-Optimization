//! Report tab. Owned by its own developer; keep the `State` + `show` interface used by main.rs.

use crate::Ctx;
use eframe::egui;

#[derive(Default)]
pub struct State {}

pub fn show(_state: &mut State, ui: &mut egui::Ui, _ctx: &Ctx) {
    ui.label("Report: not implemented yet");
}
