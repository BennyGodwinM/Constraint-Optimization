//! Constraint diagram and weight-buildup tabs. Owned by the overview/theme developer.

use crate::theme;
use acd_core::methods::Method;
use acd_core::units::{Dim, UnitSystem};
use acd_core::Solution;
use eframe::egui::{self, Color32};
use egui_plot::{Legend, Line, LineStyle, Plot, PlotPoints, Points, VLine};

pub fn diagram(ui: &mut egui::Ui, results: &[(Method, Solution)], u: UnitSystem) {
    let Some((_, s0)) = results.first() else { return };
    let p = theme::pal(ui.ctx());
    theme::caption(
        ui,
        "Each curve is the thrust (or power) loading a requirement needs at that wing loading. Everything above the thick envelope is feasible; the dot is the lightest design on it.",
        "diagram.reading",
    );
    let k = u.show(Dim::WingLoading, 1.0).0;
    let (_, unit) = u.show(Dim::WingLoading, 1.0);
    theme::plot_scope(ui, |ui| {
    Plot::new("diagram")
        .grid_spacing(36.0..=360.0)
        .legend(Legend::default().position(egui_plot::Corner::LeftBottom))
        .x_axis_label(format!("W/S ({unit})"))
        .y_axis_label(s0.axis_label.clone())
        .include_y(0.0)
        .show(ui, |pu| {
            for (mi, (m, s)) in results.iter().enumerate() {
                let tag = if mi == 0 { String::new() } else { format!(" [{}]", m.label()) };
                for (i, name) in s.constraint_names.iter().enumerate() {
                    let pts: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.per_constraint.get(i).copied().flatten().map(|v| [c.ws * k, v])).collect();
                    let mut l = Line::new(format!("{name}{tag}"), PlotPoints::from(pts)).color(theme::series_color(i)).width(1.6_f32);
                    if mi > 0 {
                        l = l.style(LineStyle::dashed_dense());
                    }
                    pu.line(l);
                }
                let env: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.required.map(|v| [c.ws * k, v])).collect();
                let mut l = Line::new(format!("feasible above{tag}"), PlotPoints::from(env)).width(if mi == 0 { 3.0_f32 } else { 2.0_f32 }).color(if mi == 0 { p.good } else { p.dim });
                if mi > 0 {
                    l = l.style(LineStyle::dashed_loose());
                }
                pu.line(l);
                let ws_hi = s.curve.last().map_or(f64::MAX, |c| c.ws);
                if mi == 0 {
                    for (name, lim) in s.wing_loading_limits.iter().filter(|(_, l)| *l <= ws_hi * 1.0001) {
                        pu.vline(VLine::new(name.clone(), lim * k).color(p.dim).style(LineStyle::dashed_dense()));
                    }
                }
                if let Some(d) = &s.design {
                    pu.points(
                        Points::new(format!("design point{tag}"), vec![[d.ws * k, d.loading]])
                            .radius(if mi == 0 { 7.0_f32 } else { 5.0_f32 })
                            .color(if mi == 0 { p.warn } else { Color32::LIGHT_GRAY }),
                    );
                }
            }
        });
    });
}

pub fn buildup(ui: &mut egui::Ui, results: &[(Method, Solution)], u: UnitSystem) {
    let Some((_, s)) = results.first() else { return };
    let p = theme::pal(ui.ctx());
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        theme::caption(ui, "Where the takeoff mass goes at the design point, and how much slack every requirement has there.", "buildup.reading");
        for n in &s.notes {
            ui.colored_label(p.warn, n);
        }
        let Some(d) = &s.design else {
            ui.label("No feasible design point. Relax a constraint or widen the sweep.");
            return;
        };
        theme::card_frame(ui.ctx()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("dp").striped(true).num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                let mut row = |a: &str, b: String| {
                    ui.label(a);
                    ui.label(egui::RichText::new(b).strong());
                    ui.end_row();
                };
                row(&format!("Minimum {}", s.objective_label), u.fmt(Dim::Mass, d.objective));
                row("Wing loading", u.fmt(Dim::WingLoading, d.ws));
                row(&s.axis_label, format!("{:.3}", d.loading));
                row("Wing area", u.fmt(Dim::Area, d.wing_area));
                row("Active", d.active.join(", "));
                row("Payload", u.fmt(Dim::Mass, d.sized.payload));
                row("Fuel", u.fmt(Dim::Mass, d.sized.fuel));
                row("Wing", u.fmt(Dim::Mass, d.sized.wing));
                row("Engines", u.fmt(Dim::Mass, d.sized.engine));
                row("Other empty", u.fmt(Dim::Mass, d.sized.fixed));
                if d.sized.lift_system > 0.0 {
                    row("Lift system", u.fmt(Dim::Mass, d.sized.lift_system));
                }
            });
        });
        ui.add_space(8.0);
        theme::card_frame(ui.ctx()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::card_title(ui, "Constraint margins at the design point");
            for (n, v) in &d.per_constraint {
                match v {
                    Some(v) => ui.label(format!("{n}: needs {v:.3} ({:+.1}% margin)", 100.0 * (d.loading - v) / d.loading)),
                    None => ui.label(format!("{n}: unreachable")),
                };
            }
        });
        if results.len() > 1 {
            ui.add_space(8.0);
            theme::card_frame(ui.ctx()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::card_title(ui, "Methods compared");
                for (m, s) in results {
                    match &s.design {
                        Some(d) => ui.label(format!("{}: {} at W/S {}, {} {:.3}", m.label(), u.fmt(Dim::Mass, d.objective), u.fmt(Dim::WingLoading, d.ws), s.axis_label, d.loading)),
                        None => ui.label(format!("{}: no feasible design", m.label())),
                    };
                }
            });
        }
    });
}
