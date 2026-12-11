use acd_core::report::{curve_csv, html, surface_csv};
use acd_core::units::{Dim, UnitSystem};
use acd_core::{solve, Project};
mod tools_cmd;
use clap::{Parser, Subcommand, ValueEnum};
use std::{fs, path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(name = "acd", version, about = "Aircraft constraint-diagram and sizing tool")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Units {
    Si,
    Imperial,
}

#[derive(Subcommand)]
enum Cmd {
    /// Solve a project file and print a summary; optionally write reports.
    Run {
        project: PathBuf,
        /// Display units (default: the project's own setting).
        #[arg(long, value_enum)]
        units: Option<Units>,
        /// Write report.html, solution.json, curve.csv and surface.csv into this directory.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Check a project file without solving it.
    Check { project: PathBuf },
    /// Print the bundled example project to stdout.
    Example,
    /// Detect and run external analysis tools (ASWING, DUST, MBDyn, MYSTRAN, CalculiX).
    Tools(tools_cmd::ToolsArgs),
}

fn load(path: &PathBuf) -> Result<Project, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Project::from_toml(&text).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.cmd {
        Cmd::Example => {
            print!("{}", include_str!("../../../examples/fighter.toml"));
            Ok(())
        }
        Cmd::Tools(a) => tools_cmd::run(a),
        Cmd::Check { project } => {
            let p = load(&project)?;
            println!("ok: '{}' with {} constraints and {} mission segments", p.name, p.constraints.len(), p.mission.len());
            Ok(())
        }
        Cmd::Run { project, units, out } => {
            let p = load(&project)?;
            let u = match units {
                Some(Units::Si) => UnitSystem::Si,
                Some(Units::Imperial) => UnitSystem::Imperial,
                None => p.units,
            };
            let t0 = std::time::Instant::now();
            let s = solve(&p);
            let dt = t0.elapsed();
            println!("{}  (solved in {:.1} ms on {} threads)", s.name, dt.as_secs_f64() * 1e3, rayon_threads());
            match &s.design {
                None => println!("No feasible design point found."),
                Some(d) => {
                    println!("  objective      minimum {} = {}", s.objective_label, u.fmt(Dim::Mass, d.objective));
                    println!("  W/S            {}", u.fmt(Dim::WingLoading, d.ws));
                    println!("  {:<14} {:.3}", s.axis_label, d.loading);
                    println!("  wing area      {}", u.fmt(Dim::Area, d.wing_area));
                    println!("  active         {}", d.active.join(", "));
                    println!(
                        "  buildup        payload {} | fuel {} | wing {} | engine {} | other {}",
                        u.fmt(Dim::Mass, d.sized.payload),
                        u.fmt(Dim::Mass, d.sized.fuel),
                        u.fmt(Dim::Mass, d.sized.wing),
                        u.fmt(Dim::Mass, d.sized.engine),
                        u.fmt(Dim::Mass, d.sized.fixed)
                    );
                }
            }
            if let Some(dir) = out {
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let w = |name: &str, text: String| fs::write(dir.join(name), text).map_err(|e| e.to_string());
                w("report.html", html(&p, &s, u))?;
                w("solution.json", serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?)?;
                w("curve.csv", curve_csv(&s))?;
                w("surface.csv", surface_csv(&s))?;
                println!("wrote report.html, solution.json, curve.csv, surface.csv to {}", dir.display());
            }
            Ok(())
        }
    }
}

fn rayon_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}
