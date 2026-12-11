//! Overview dashboard tab. Owned by the overview/theme developer.

use crate::Ctx;
use eframe::egui;

#[derive(Default)]
pub struct State {}

pub fn show(_state: &mut State, ui: &mut egui::Ui, _ctx: &Ctx) {
    ui.label("Overview: not implemented yet");
}
