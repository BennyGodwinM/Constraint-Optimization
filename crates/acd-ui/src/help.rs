//! In-app help: `?` tips next to controls, a searchable guide window and a first-run tour.
//! Owned by the help developer. Keep this public API stable; main.rs and the other tabs call it.

use eframe::egui;

/// Small `?` button; hovering shows the short text for `topic`, clicking opens the guide on it.
/// Unknown topics render nothing so call sites never break.
pub fn tip(_ui: &mut egui::Ui, _topic: &str) {}

/// Label followed by a `?` tip, for form rows.
pub fn labelled(ui: &mut egui::Ui, text: &str, topic: &str) {
    ui.label(text);
    tip(ui, topic);
}

#[derive(Default)]
pub struct State {
    pub open: bool,
    pub topic: Option<String>,
}

/// Draw the guide window (when open). Call once per frame from the shell.
pub fn show_guide(_ctx: &egui::Context, _state: &mut State) {}

/// Request that the guide opens on `topic`.
pub fn open(state: &mut State, topic: &str) {
    state.open = true;
    state.topic = Some(topic.to_string());
}
