//! `acd pareto`: multi-objective trade study over the (W/S, T/W) design space.

use acd_core::pareto::{pareto_front, weighted_sweep, Metric, ParetoResult};
use acd_core::units::UnitSystem;
use acd_core::{solve, Project};
use clap::Args;
use std::{fmt::Write as _, fs, path::PathBuf};

#[derive(Args)]
pub struct ParetoArgs {
    pub project: PathBuf,
    /// Comma-separated objectives to minimise: w0, empty, fuel, area, thrust (at least one).
    #[arg(long, value_delimiter = ',', default_value = "w0,thrust")]
    pub objectives: Vec<String>,
    /// Optional weights (same count as objectives) for the weighted-sum score.
    #[arg(long, value_delimiter = ',')]
    pub weights: Option<Vec<f64>>,
    /// Weighted-sum sweep resolution (divisions per axis); 0 disables the sweep.
    #[arg(long, default_value_t = 10)]
    pub sweep: usize,
    /// Use SI instead of the project's display units.
    #[arg(long)]
    pub si: bool,
    /// Write pareto.csv, pareto.json and sweep.csv into this directory.
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Also write PDF/XLSX reports including the trade study into `--out`.
    #[arg(long)]
    pub reports: bool,
}

pub fn parse_objectives(list: &[String]) -> Result<Vec<Metric>, String> {
    let m: Result<Vec<Metric>, String> = list
        .iter()
        .map(|s| {
            Metric::parse(s).ok_or_else(|| {
                format!("unknown objective '{s}' (use w0, empty, fuel, area, thrust, cost)")
            })
        })
        .collect();
    let m = m?;
    if m.is_empty() {
        return Err("at least one objective is required".into());
    }
    Ok(m)
}

pub fn study(
    p: &Project,
    objectives: &[Metric],
    weights: Option<&[f64]>,
) -> (acd_core::Solution, ParetoResult) {
    let s = solve(p);
    let r = pareto_front(p, &s, objectives, weights);
    (s, r)
}

pub fn run(a: ParetoArgs) -> Result<(), String> {
    let text = fs::read_to_string(&a.project)
        .map_err(|e| format!("cannot read {}: {e}", a.project.display()))?;
    let p = Project::from_toml(&text).map_err(|e| e.to_string())?;
    let obj = parse_objectives(&a.objectives)?;
    if let Some(w) = &a.weights {
        if w.len() != obj.len() {
            return Err("--weights needs one value per objective".into());
        }
    }
    let u = if a.si { UnitSystem::Si } else { p.units };
    let prop = p.propulsion.is_propeller();
    let t0 = std::time::Instant::now();
    let (s, r) = study(&p, &obj, a.weights.as_deref());
    println!(
        "{}: {} non-dominated designs of {} candidates ({:.0} ms)",
        s.name,
        r.front.len(),
        r.candidates_evaluated,
        t0.elapsed().as_secs_f64() * 1e3
    );
    let heads: Vec<String> = obj
        .iter()
        .map(|m| format!("{} [{}]", m.label(), m.display(u, prop, 1.0).1))
        .collect();
    println!(
        "{:>4} {:>10} {:>8}  {}",
        "#",
        "W/S",
        s.axis_label,
        heads.join("  ")
    );
    let step = (r.front.len() / 25).max(1);
    for (i, f) in r.front.iter().enumerate().filter(|(i, _)| i % step == 0) {
        let vals: Vec<String> = obj
            .iter()
            .zip(&f.values)
            .map(|(m, v)| format!("{:>12.1}", m.display(u, prop, *v).0))
            .collect();
        let mark = if r.best_score == Some(i) {
            "  <- best weighted score"
        } else {
            ""
        };
        println!(
            "{:>4} {:>10.1} {:>8.3}  {}{mark}",
            i + 1,
            u.show(acd_core::units::Dim::WingLoading, f.candidate.ws).0,
            f.candidate.loading,
            vals.join("  ")
        );
    }
    let sweep = if a.sweep > 0 {
        weighted_sweep(&p, &s, &obj, a.sweep)
    } else {
        Vec::new()
    };
    if let Some(dir) = a.out {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut csv = format!(
            "ws_N_m2,{},{}\n",
            s.axis_label.replace(',', ""),
            obj.iter()
                .map(|m| m.label().replace(' ', "_"))
                .collect::<Vec<_>>()
                .join(",")
        );
        for f in &r.front {
            let _ = writeln!(
                csv,
                "{:.4},{:.5},{}",
                f.candidate.ws,
                f.candidate.loading,
                f.values
                    .iter()
                    .map(|v| format!("{v:.4}"))
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
        fs::write(dir.join("pareto.csv"), csv).map_err(|e| e.to_string())?;
        fs::write(
            dir.join("pareto.json"),
            serde_json::to_string_pretty(&r).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let mut sc = String::from("weights,ws_N_m2,loading,values,score\n");
        for w in &sweep {
            let _ = writeln!(
                sc,
                "{:?},{:.4},{:.5},{:?},{:.5}",
                w.weights, w.candidate.ws, w.candidate.loading, w.values, w.score
            );
        }
        fs::write(dir.join("sweep.csv"), sc.replace(", ", ";")).map_err(|e| e.to_string())?;
        println!(
            "wrote pareto.csv, pareto.json, sweep.csv to {}",
            dir.display()
        );
        if a.reports {
            let input = acd_report::ReportInput::new(&p, &s, u).with_pareto(&r);
            let files = acd_report::write_all(
                &input,
                &[acd_report::Format::Pdf, acd_report::Format::Xlsx],
                &dir,
            )
            .map_err(|e| e.to_string())?;
            println!("wrote {} report files", files.len());
        }
    }
    Ok(())
}
