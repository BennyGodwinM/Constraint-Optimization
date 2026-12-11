#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod help;
mod surface3d;
mod tab_editor;
mod tab_overview;
mod theme;
mod tab_mdo;
mod tab_pareto;
mod tab_report;
mod tab_tools;
mod worker;

use acd_core::layout::{Layout, LayoutKind, LiftSystem};
use acd_core::library::{self, Params};
use acd_core::methods::Method;
use acd_core::sizing::Objective;
use acd_core::units::{Dim, UnitSystem};
use acd_core::weights::{Adjust, RaymerClass, RoskamClass, WeightModel};
use acd_core::{Project, Solution};
use eframe::egui::{self, Color32};
use egui_plot::{Legend, Line, LineStyle, Plot, PlotPoints, Points, VLine};
use std::path::PathBuf;
use worker::{Request, Worker};

const EXAMPLE: &str = include_str!("../../../examples/fighter.toml");
const PALETTE: [Color32; 8] = [
    Color32::from_rgb(78, 121, 167),
    Color32::from_rgb(242, 142, 43),
    Color32::from_rgb(89, 161, 79),
    Color32::from_rgb(225, 87, 89),
    Color32::from_rgb(176, 122, 161),
    Color32::from_rgb(118, 183, 178),
    Color32::from_rgb(237, 201, 72),
    Color32::from_rgb(156, 117, 95),
];

/// Read-only view of the application state handed to each tab.
pub struct Ctx<'a> {
    pub project: &'a Project,
    /// Result for the project's own method (None while the first solve runs).
    pub solution: Option<&'a Solution>,
    /// Primary result first, then overlay methods.
    pub results: &'a [(Method, Solution)],
    pub units: UnitSystem,
    pub egui: &'a egui::Context,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Overview,
    Editor,
    Diagram,
    Surface,
    Buildup,
    Pareto,
    Optimizer,
    Tools,
    Report,
}

impl Tab {
    const ALL: [(Tab, &'static str); 9] = [
        (Tab::Overview, "Overview"),
        (Tab::Editor, "Edit project"),
        (Tab::Diagram, "Constraint diagram"),
        (Tab::Surface, "3D weight surface"),
        (Tab::Buildup, "Buildup"),
        (Tab::Pareto, "Trade study"),
        (Tab::Optimizer, "OpenMDAO"),
        (Tab::Tools, "Analysis tools"),
        (Tab::Report, "Reports"),
    ];
}

#[derive(PartialEq, Clone, Copy)]
enum Family {
    Simple,
    Raymer,
    Roskam,
}

fn family(w: &WeightModel) -> Family {
    match w {
        WeightModel::Simple => Family::Simple,
        WeightModel::Raymer { .. } | WeightModel::RaymerCustom { .. } => Family::Raymer,
        _ => Family::Roskam,
    }
}

struct App {
    project: Project,
    results: Vec<(Method, Solution)>,
    overlay: Vec<Method>,
    units: UnitSystem,
    tab: Tab,
    worker: Worker,
    generation: u64,
    dirty: bool,
    solving: bool,
    last_solve_ms: f64,
    path_text: String,
    status: String,
    view: surface3d::View,
    surface_pick: Option<(f64, f64)>,
    pareto: tab_pareto::State,
    mdo: tab_mdo::State,
    tools: tab_tools::State,
    report: tab_report::State,
    overview: tab_overview::State,
    editor: tab_editor::State,
    help: help::State,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let project = Project::from_toml(EXAMPLE).expect("bundled example is valid");
        let tab = match std::env::args().nth(1).as_deref() {
            Some("surface") => Tab::Surface,
            Some("buildup") => Tab::Buildup,
            Some("pareto") => Tab::Pareto,
            Some("mdo") => Tab::Optimizer,
            Some("tools") => Tab::Tools,
            Some("report") => Tab::Report,
            Some("editor") => Tab::Editor,
            Some("diagram") => Tab::Diagram,
            _ => Tab::Overview,
        };
        theme::apply(&cc.egui_ctx, true);
        App {
            units: project.units,
            project,
            results: Vec::new(),
            overlay: Vec::new(),
            tab,
            worker: Worker::spawn(cc.egui_ctx.clone()),
            generation: 0,
            dirty: true,
            solving: false,
            last_solve_ms: 0.0,
            path_text: String::new(),
            status: "Example project loaded.".into(),
            view: surface3d::View::default(),
            surface_pick: None,
            pareto: Default::default(),
            mdo: Default::default(),
            tools: Default::default(),
            report: Default::default(),
            overview: Default::default(),
            editor: Default::default(),
            help: Default::default(),
        }
    }

    fn set_project(&mut self, p: Project, msg: String) {
        self.units = p.units;
        self.project = p;
        self.status = msg;
        self.dirty = true;
    }

    fn load(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Project::from_toml(&t).map_err(|e| e.to_string())) {
            Ok(p) => {
                self.path_text = path.display().to_string();
                self.set_project(p, format!("Loaded {}", path.display()));
            }
            Err(e) => self.status = format!("Could not load project: {e}"),
        }
    }

    fn save(&mut self, path: PathBuf) {
        let mut p = self.project.clone();
        p.units = self.units;
        self.status = match toml::to_string_pretty(&p).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string())) {
            Ok(()) => format!("Saved {}", path.display()),
            Err(e) => format!("Could not save project: {e}"),
        };
    }

    fn poll_worker(&mut self) {
        while let Ok(r) = self.worker.rx.try_recv() {
            if r.generation == self.generation {
                self.results = r.results;
                self.last_solve_ms = r.elapsed.as_secs_f64() * 1e3;
                self.solving = false;
            }
        }
    }

    fn request_solve(&mut self) {
        self.generation += 1;
        self.worker.post(Request { generation: self.generation, project: self.project.clone(), overlay: self.overlay.clone() });
        self.solving = true;
        self.dirty = false;
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let mut ch = false;
        egui::CollapsingHeader::new("Project").default_open(true).show(ui, |ui| {
            ui.label(egui::RichText::new(&self.project.name).strong());
            ui.horizontal(|ui| {
                #[cfg(windows)]
                {
                    if ui.button("Open…").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Project", &["toml"]).pick_file() {
                            self.load(p);
                        }
                    }
                    if ui.button("Save as…").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Project", &["toml"]).set_file_name("project.toml").save_file() {
                            self.save(p);
                        }
                    }
                }
                if ui.button("Reset").on_hover_text("Reload the bundled example").clicked() {
                    self.set_project(Project::from_toml(EXAMPLE).unwrap(), "Example project loaded.".into());
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path_text).hint_text("path/to/project.toml").desired_width(170.0));
                if ui.button("Load").clicked() && !self.path_text.is_empty() {
                    self.load(PathBuf::from(self.path_text.clone()));
                }
                if ui.button("Save").clicked() && !self.path_text.is_empty() {
                    self.save(PathBuf::from(self.path_text.clone()));
                }
            });
            egui::ComboBox::from_label("New from class").selected_text("choose…").show_ui(ui, |ui| {
                for &c in library::classes() {
                    if ui.selectable_label(false, c.label()).clicked() {
                        match library::instantiate(c, &Params::default()) {
                            Ok(p) => self.set_project(p, format!("New {} project (starting values are placeholders, edit them).", c.label())),
                            Err(e) => self.status = format!("Could not create project: {e}"),
                        }
                    }
                }
            });
        });
        egui::CollapsingHeader::new("Setup").default_open(true).show(ui, |ui| {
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
                ch = true;
            }
            let mut m = self.project.method;
            egui::ComboBox::from_label("Method").selected_text(m.label()).show_ui(ui, |ui| {
                for &x in Method::ALL.iter() {
                    ui.selectable_value(&mut m, x, x.label()).on_hover_text(x.citation());
                }
            });
            if m != self.project.method {
                self.project.method = m;
                ch = true;
            }
            ui.label("Overlay methods on the diagram:");
            ui.horizontal_wrapped(|ui| {
                for &x in Method::ALL.iter() {
                    let mut on = self.overlay.contains(&x);
                    if ui.checkbox(&mut on, x.label()).changed() {
                        if on {
                            self.overlay.push(x);
                        } else {
                            self.overlay.retain(|y| *y != x);
                        }
                        ch = true;
                    }
                }
            });
            let mut kind = self.project.layout.kind;
            egui::ComboBox::from_label("Layout").selected_text(kind.label()).show_ui(ui, |ui| {
                for &k in Layout::all() {
                    ui.selectable_value(&mut kind, k, k.label()).on_hover_text(k.description());
                }
            });
            let mut lift = self.project.layout.lift_system;
            egui::ComboBox::from_label("Lift system").selected_text(lift.label()).show_ui(ui, |ui| {
                for &l in Layout::all_lift_systems() {
                    ui.selectable_value(&mut lift, l, l.label()).on_hover_text(l.description());
                }
            });
            if kind != self.project.layout.kind || lift != self.project.layout.lift_system {
                self.project.layout.kind = kind;
                self.project.layout.lift_system = lift;
                ch = true;
            }
            let fam = family(&self.project.weight_model);
            let mut new_fam = fam;
            egui::ComboBox::from_label("Weight model").selected_text(self.project.weight_model.label()).show_ui(ui, |ui| {
                ui.selectable_value(&mut new_fam, Family::Simple, "Simple");
                ui.selectable_value(&mut new_fam, Family::Raymer, "Raymer (Table 3.1)");
                ui.selectable_value(&mut new_fam, Family::Roskam, "Roskam Part I");
            });
            if new_fam != fam {
                self.project.weight_model = match new_fam {
                    Family::Simple => WeightModel::Simple,
                    Family::Raymer => WeightModel::Raymer { class: RaymerClass::all()[0], composite: false, variable_sweep: false, adjust: Adjust::default() },
                    Family::Roskam => WeightModel::Roskam { class: RoskamClass::all()[0], adjust: Adjust::default() },
                };
                ch = true;
            }
            match &mut self.project.weight_model {
                WeightModel::Raymer { class, composite, variable_sweep, .. } => {
                    let mut c = *class;
                    egui::ComboBox::from_label("Raymer class").selected_text(c.label()).show_ui(ui, |ui| {
                        for &x in RaymerClass::all() {
                            ui.selectable_value(&mut c, x, x.label());
                        }
                    });
                    ch |= c != *class;
                    *class = c;
                    ch |= ui.checkbox(composite, "Composite structure").changed();
                    ch |= ui.checkbox(variable_sweep, "Variable sweep").changed();
                }
                WeightModel::Roskam { class, .. } => {
                    let mut c = *class;
                    egui::ComboBox::from_label("Roskam class").selected_text(c.label()).show_ui(ui, |ui| {
                        for &x in RoskamClass::all() {
                            ui.selectable_value(&mut c, x, x.label());
                        }
                    });
                    ch |= c != *class;
                    *class = c;
                }
                _ => {}
            }
        });
        egui::CollapsingHeader::new("Aerodynamics").default_open(true).show(ui, |ui| {
            let a = &mut self.project.aero;
            ch |= ui.add(egui::Slider::new(&mut a.cd0, 0.008..=0.05).clamping(egui::SliderClamping::Never).text("CD0")).changed();
            ch |= ui.add(egui::Slider::new(&mut a.k1, 0.03..=0.25).clamping(egui::SliderClamping::Never).text("K1")).changed();
            ch |= ui.add(egui::Slider::new(&mut a.cl_max_clean, 0.8..=2.2).clamping(egui::SliderClamping::Never).text("CLmax clean")).changed();
            ch |= ui.add(egui::Slider::new(&mut a.cl_max_takeoff, 1.0..=3.0).clamping(egui::SliderClamping::Never).text("CLmax takeoff")).changed();
            ch |= ui.add(egui::Slider::new(&mut a.cl_max_landing, 1.0..=3.5).clamping(egui::SliderClamping::Never).text("CLmax landing")).changed();
        });
        egui::CollapsingHeader::new("Weights").default_open(true).show(ui, |ui| {
            let m = &mut self.project.masses;
            let scale = self.units.show(Dim::Mass, 1.0).0;
            let unit = self.units.show(Dim::Mass, 1.0).1;
            let mut payload = m.payload.0 * scale;
            if ui.add(egui::Slider::new(&mut payload, 100.0 * scale..=60000.0 * scale).logarithmic(true).clamping(egui::SliderClamping::Never).text(format!("payload ({unit})"))).changed() {
                m.payload.0 = payload / scale;
                ch = true;
            }
            ch |= ui.add(egui::Slider::new(&mut m.fixed_fraction, 0.05..=0.45).clamping(egui::SliderClamping::Never).text("fixed fraction")).changed();
            ch |= ui.add(egui::Slider::new(&mut m.wing_mass_per_area, 5.0..=80.0).clamping(egui::SliderClamping::Never).text("wing kg/m²")).changed();
            ch |= ui.add(egui::Slider::new(&mut m.engine_specific, 2.0..=15.0).clamping(egui::SliderClamping::Never).text("engine T/W")).changed();
        });
        if ch {
            self.dirty = true;
        }
    }

    fn diagram(&self, ui: &mut egui::Ui) {
        let Some((_, s0)) = self.results.first() else { return };
        let u = self.units;
        let k = u.show(Dim::WingLoading, 1.0).0;
        let (_, unit) = u.show(Dim::WingLoading, 1.0);
        Plot::new("diagram")
            .legend(Legend::default().position(egui_plot::Corner::LeftBottom))
            .x_axis_label(format!("W/S ({unit})"))
            .y_axis_label(s0.axis_label.clone())
            .include_y(0.0)
            .show(ui, |pu| {
                for (mi, (m, s)) in self.results.iter().enumerate() {
                    let tag = if mi == 0 { String::new() } else { format!(" [{}]", m.label()) };
                    for (i, name) in s.constraint_names.iter().enumerate() {
                        let pts: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.per_constraint.get(i).copied().flatten().map(|v| [c.ws * k, v])).collect();
                        let mut l = Line::new(format!("{name}{tag}"), PlotPoints::from(pts)).color(PALETTE[i % PALETTE.len()]);
                        if mi > 0 {
                            l = l.style(LineStyle::dashed_dense());
                        }
                        pu.line(l);
                    }
                    let env: Vec<[f64; 2]> = s.curve.iter().filter_map(|c| c.required.map(|v| [c.ws * k, v])).collect();
                    let mut l = Line::new(format!("feasible above{tag}"), PlotPoints::from(env)).width(if mi == 0 { 3.0 } else { 2.0 }).color(if mi == 0 { Color32::from_rgb(40, 160, 70) } else { Color32::from_gray(190) });
                    if mi > 0 {
                        l = l.style(LineStyle::dashed_loose());
                    }
                    pu.line(l);
                    let ws_hi = s.curve.last().map_or(f64::MAX, |c| c.ws);
                    if mi == 0 {
                        for (name, lim) in s.wing_loading_limits.iter().filter(|(_, l)| *l <= ws_hi * 1.0001) {
                            pu.vline(VLine::new(name.clone(), lim * k).style(LineStyle::dashed_dense()));
                        }
                    }
                    if let Some(d) = &s.design {
                        pu.points(Points::new(format!("design point{tag}"), vec![[d.ws * k, d.loading]]).radius(if mi == 0 { 7.0_f32 } else { 5.0_f32 }).color(if mi == 0 { Color32::from_rgb(255, 220, 0) } else { Color32::LIGHT_GRAY }));
                    }
                }
            });
    }

    fn buildup(&self, ui: &mut egui::Ui) {
        let u = self.units;
        let Some((_, s)) = self.results.first() else { return };
        for n in &s.notes {
            ui.colored_label(Color32::from_rgb(230, 170, 60), n);
        }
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
            if d.sized.lift_system > 0.0 {
                row("Lift system", u.fmt(Dim::Mass, d.sized.lift_system));
            }
        });
        ui.separator();
        ui.label("Constraint margins at the design point");
        for (n, v) in &d.per_constraint {
            match v {
                Some(v) => ui.label(format!("{n}: needs {v:.3} ({:+.1}% margin)", 100.0 * (d.loading - v) / d.loading)),
                None => ui.label(format!("{n}: unreachable")),
            };
        }
        if self.results.len() > 1 {
            ui.separator();
            ui.label("Methods compared");
            for (m, s) in &self.results {
                match &s.design {
                    Some(d) => ui.label(format!("{}: {} at W/S {}, {} {:.3}", m.label(), u.fmt(Dim::Mass, d.objective), u.fmt(Dim::WingLoading, d.ws), s.axis_label, d.loading)),
                    None => ui.label(format!("{}: no feasible design", m.label())),
                };
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();
        if self.dirty {
            self.request_solve();
        }
        help::show_guide(ctx, &mut self.help);
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
                    let state = if self.solving { "solving…".to_string() } else { format!("solved in {:.1} ms", self.last_solve_ms) };
                    ui.label(format!("{state} · {threads} threads"));
                });
            });
        });
        egui::SidePanel::left("controls").min_width(300.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (t, label) in Tab::ALL {
                    ui.selectable_value(&mut self.tab, t, label);
                }
                if ui.button("? Guide").clicked() {
                    self.help.open = !self.help.open;
                }
            });
            ui.separator();
            if self.results.is_empty() {
                ui.label("Solving…");
                return;
            }
            match self.tab {
                Tab::Overview => {
                    let c = Ctx { project: &self.project, solution: self.results.first().map(|r| &r.1), results: &self.results, units: self.units, egui: ctx };
                    tab_overview::show(&mut self.overview, ui, &c);
                }
                Tab::Editor => {
                    if tab_editor::show(&mut self.editor, ui, &mut self.project, self.units) {
                        self.dirty = true;
                    }
                }
                Tab::Diagram => self.diagram(ui),
                Tab::Surface => {
                    let s = &self.results[0].1;
                    surface3d::show(ui, s, self.units, &mut self.view, &mut self.surface_pick);
                }
                Tab::Buildup => self.buildup(ui),
                _ => {
                    let c = Ctx { project: &self.project, solution: self.results.first().map(|r| &r.1), results: &self.results, units: self.units, egui: ctx };
                    match self.tab {
                        Tab::Pareto => tab_pareto::show(&mut self.pareto, ui, &c),
                        Tab::Optimizer => tab_mdo::show(&mut self.mdo, ui, &c),
                        Tab::Tools => tab_tools::show(&mut self.tools, ui, &c),
                        Tab::Report => tab_report::show(&mut self.report, ui, &c),
                        _ => {}
                    }
                }
            }
        });
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1360.0, 820.0]).with_title("Aircraft Constraint Designer"),
        ..Default::default()
    };
    eframe::run_native("acd-ui", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
