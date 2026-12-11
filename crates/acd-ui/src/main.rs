#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod surface3d;

use acd_core::report;
use acd_core::sizing::Objective;
use acd_core::units::{Dim, UnitSystem};
use acd_core::{solve, Project, Solution};
use eframe::egui;
use egui_plot::{Legend, Line, Plot, PlotPoints, Points, VLine};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

const EXAMPLE: &str = include_str!("../../../examples/fighter.toml");

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Diagram,
    Surface,
    Buildup,
}

struct App {
    project: Project,
    solution: Option<Solution>,
    units: UnitSystem,
    tab: Tab,
    path_text: String,
    status: String,
    generation: u64,
    tx: Sender<(u64, Solution)>,
    rx: Receiver<(u64, Solution)>,
    view: surface3d::View,
    dirty: bool,
}

impl App {
    fn new() -> Self {
        let project = Project::from_toml(EXAMPLE).expect("bundled example is valid");
        let (tx, rx) = channel();
        let units = project.units;
        App {
            project,
            solution: None,
            units,
            tab: match std::env::args().nth(1).as_deref() {
                Some("surface") => Tab::Surface,
                Some("buildup") => Tab::Buildup,
                _ => Tab::Diagram,
            },
            path_text: String::new(),
            status: "Example project loaded.".into(),
            generation: 0,
            tx,
            rx,
            view: surface3d::View::default(),
            dirty: true,
        }
    }

    /// Re-solve on a worker thread; stale results are dropped by generation number.
    fn request_solve(&mut self, ctx: &egui::Context) {
        self.generation += 1;
        let (g, p, tx, ctx) = (self.generation, self.project.clone(), self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let s = solve(&p);
            let _ = tx.send((g, s));
            ctx.request_repaint();
        });
        self.dirty = false;
    }

    fn load(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Project::from_toml(&t).map_err(|e| e.to_string())) {
            Ok(p) => {
                self.units = p.units;
                self.project = p;
                self.status = format!("Loaded {}", path.display());
                self.path_text = path.display().to_string();
                self.dirty = true;
            }
            Err(e) => self.status = format!("Could not load project: {e}"),
        }
    }

    fn save_reports(&mut self) {
        let Some(s) = &self.solution else { return };
        let dir = PathBuf::from("acd-report");
        let r = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(dir.join("report.html"), report::html(&self.project, s, self.units)))
            .and_then(|_| std::fs::write(dir.join("curve.csv"), report::curve_csv(s)))
            .and_then(|_| std::fs::write(dir.join("surface.csv"), report::surface_csv(s)))
            .and_then(|_| std::fs::write(dir.join("project.toml"), toml::to_string_pretty(&self.project).unwrap_or_default()));
        self.status = match r {
            Ok(()) => format!("Wrote report to {}", dir.canonicalize().unwrap_or(dir).display()),
            Err(e) => format!("Could not write report: {e}"),
        };
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Project");
        ui.label(&self.project.name);
        ui.horizontal(|ui| {
            #[cfg(windows)]
            if ui.button("Open…").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Project", &["toml"]).pick_file() {
                    self.load(p);
                }
            }
            ui.text_edit_singleline(&mut self.path_text);
            if ui.button("Load").clicked() && !self.path_text.is_empty() {
                self.load(PathBuf::from(self.path_text.clone()));
            }
        });
        if ui.button("Reset to example").clicked() {
            self.project = Project::from_toml(EXAMPLE).unwrap();
            self.dirty = true;
        }
        ui.separator();
        egui::ComboBox::from_label("Units").selected_text(format!("{:?}", self.units)).show_ui(ui, |ui| {
            ui.selectable_value(&mut self.units, UnitSystem::Si, "SI");
            ui.selectable_value(&mut self.units, UnitSystem::Imperial, "Imperial");
        });
        let mut obj = self.project.objective;
        egui::ComboBox::from_label("Minimize").selected_text(obj.label()).show_ui(ui, |ui| {
            ui.selectable_value(&mut obj, Objective::TakeoffWeight, "takeoff weight");
            ui.selectable_value(&mut obj, Objective::EmptyWeight, "empty weight");
            ui.selectable_value(&mut obj, Objective::FuelWeight, "fuel weight");
        });
        if obj != self.project.objective {
            self.project.objective = obj;
            self.dirty = true;
        }
        ui.separator();
        ui.heading("Aerodynamics");
        let a = &mut self.project.aero;
        let mut ch = false;
        ch |= ui.add(egui::Slider::new(&mut a.cd0, 0.008..=0.05).text("CD0")).changed();
        ch |= ui.add(egui::Slider::new(&mut a.k1, 0.03..=0.25).text("K1")).changed();
        ch |= ui.add(egui::Slider::new(&mut a.cl_max_clean, 0.8..=2.2).text("CLmax clean")).changed();
        ch |= ui.add(egui::Slider::new(&mut a.cl_max_takeoff, 1.0..=3.0).text("CLmax takeoff")).changed();
        ch |= ui.add(egui::Slider::new(&mut a.cl_max_landing, 1.0..=3.5).text("CLmax landing")).changed();
        ui.heading("Weights");
        let m = &mut self.project.masses;
        let mut payload = self.units.show(Dim::Mass, m.payload.0).0;
        let (_, unit) = self.units.show(Dim::Mass, 1.0);
        let scale = self.units.show(Dim::Mass, 1.0).0;
        if ui.add(egui::Slider::new(&mut payload, 100.0 * scale..=20000.0 * scale).text(format!("payload ({unit})"))).changed() {
            m.payload.0 = payload / scale;
            ch = true;
        }
        ch |= ui.add(egui::Slider::new(&mut m.fixed_fraction, 0.05..=0.45).text("fixed fraction")).changed();
        ch |= ui.add(egui::Slider::new(&mut m.wing_mass_per_area, 5.0..=80.0).text("wing kg/m²")).changed();
        ch |= ui.add(egui::Slider::new(&mut m.engine_specific, 2.0..=15.0).text("engine T/W")).changed();
        if ch {
            self.dirty = true;
        }
        ui.separator();
        if ui.button("Export report (HTML, CSV)").clicked() {
            self.save_reports();
        }
        ui.label(&self.status);
    }

    fn diagram(&self, ui: &mut egui::Ui, s: &Solution) {
        let u = self.units;
        let k = u.show(Dim::WingLoading, 1.0).0;
        let (_, unit) = u.show(Dim::WingLoading, 1.0);
        Plot::new("diagram")
            .legend(Legend::default())
            .x_axis_label(format!("W/S ({unit})"))
            .y_axis_label(s.axis_label.clone())
            .include_y(0.0)
            .show(ui, |pu| {
                for (i, name) in s.constraint_names.iter().enumerate() {
                    let pts: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.per_constraint.get(i).copied().flatten().map(|v| [c.ws * k, v])).collect();
                    pu.line(Line::new(name.clone(), PlotPoints::from(pts)));
                }
                let env: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.required.map(|v| [c.ws * k, v])).collect();
                pu.line(Line::new("feasible above", PlotPoints::from(env)).width(3.0_f32).color(egui::Color32::from_rgb(40, 160, 70)));
                let ws_hi = s.curve.last().map_or(f64::MAX, |c| c.ws);
                for (name, lim) in s.wing_loading_limits.iter().filter(|(_, l)| *l <= ws_hi * 1.0001) {
                    pu.vline(VLine::new(name.clone(), lim * k).style(egui_plot::LineStyle::dashed_dense()));
                }
                if let Some(d) = &s.design {
                    pu.points(Points::new("design point", vec![[d.ws * k, d.loading]]).radius(7.0_f32).color(egui::Color32::from_rgb(255, 220, 0)));
                }
            });
    }

    fn buildup(&self, ui: &mut egui::Ui, s: &Solution) {
        let u = self.units;
        let Some(d) = &s.design else {
            ui.label("No feasible design point. Relax a constraint or widen the sweep.");
            return;
        };
        egui::Grid::new("dp").striped(true).show(ui, |ui| {
            let mut row = |a: &str, b: String| {
                ui.label(a);
                ui.label(b);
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
        });
        ui.separator();
        ui.label("Constraint margins at the design point");
        for (n, v) in &d.per_constraint {
            match v {
                Some(v) => ui.label(format!("{n}: needs {v:.3} ({:+.1}% margin)", 100.0 * (d.loading - v) / d.loading)),
                None => ui.label(format!("{n}: unreachable")),
            };
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok((g, s)) = self.rx.try_recv() {
            if g == self.generation {
                self.solution = Some(s);
            }
        }
        if self.dirty {
            self.request_solve(ctx);
        }
        egui::SidePanel::left("controls").min_width(300.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Diagram, "Constraint diagram");
                ui.selectable_value(&mut self.tab, Tab::Surface, "3D weight surface");
                ui.selectable_value(&mut self.tab, Tab::Buildup, "Buildup");
            });
            ui.separator();
            let Some(s) = self.solution.clone() else {
                ui.label("Solving…");
                return;
            };
            match self.tab {
                Tab::Diagram => self.diagram(ui, &s),
                Tab::Surface => surface3d::show(ui, &s, self.units, &mut self.view),
                Tab::Buildup => self.buildup(ui, &s),
            }
        });
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 780.0]).with_title("Aircraft Constraint Designer"),
        ..Default::default()
    };
    eframe::run_native("acd-ui", opts, Box::new(|_cc| Ok(Box::new(App::new()))))
}
