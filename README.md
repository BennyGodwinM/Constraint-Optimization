# Constraint-Optimization

Open-source aircraft constraint analysis and sizing for Windows, written in Rust. Fast and
multi-threaded; a CLI and a desktop UI share one engine.

**Status: v0.1, early.** It sizes a fixed-wing aircraft from a constraint diagram and finds the
minimum-weight design point. See `docs/research-brief.md` for what is implemented, what is
still to be verified against the textbooks, and the roadmap.

## What works now

* Constraint library: cruise, sustained turn, climb, specific excess power, ceiling, takeoff
  ground roll, landing roll, stall (Mattingly/Nicolai master equation).
* Jet and propeller propulsion lapse models (jet models checked against Mattingly, *Aircraft Engine Design* 2e).
* Takeoff constraint uses Mattingly's integrated ground roll plus rotation distance.
* Mission fuel fractions (Breguet) coupled to wing loading through L/D.
* Weight closure over `(W/S, T/W)`: an interactive 3D surface, the constraint envelope on it,
  and the minimum of the chosen objective (takeoff, empty or fuel weight).
* Units: inputs may be written `"5000 ft"`, `"250 kt"`, `"100 psf"`; display in SI or imperial.
* Reports: self-contained HTML (diagram, weight buildup, mission, margins), JSON, CSV.

* OpenMDAO optimizer (`acd-mdo`): gradient-based optimization with the same physics, active
  constraints and Lagrange multipliers, KKT and derivative checks, post-optimal sensitivities
  of the optimum to every input, multistart, Pareto fronts, parametric studies, extra design
  variables, parallel studies, and the same textbook methods, layouts and weight models as the Rust engine (unsupported fields are rejected by name). See `python/README.md`.

Not done yet: ASWING/DUST/MBDyn/MYSTRAN/CalculiX hooks, PDF/Excel export,
Raymer/Torenbeek method overlays, military requirement library beyond the generic cases,
unconventional-layout models.

## Use

    cargo run --release -p acd -- run examples/fighter.toml --out out
    cargo run --release -p acd -- run examples/fighter.toml --units si
    cargo run --release -p acd-ui            # desktop app with live sliders
    cargo run --release -p acd-mdo -- run examples/turboprop_trainer.toml --out out   # OpenMDAO

`acd example` prints the example project. Windows builds are attached to GitHub releases
(push a `v*` tag).

## Layout

    crates/acd-core   engine: units, atmosphere, constraints, mission, sizing, sweeps, reports
    crates/acd-cli    `acd` command line
    crates/acd-ui     `acd-ui` desktop app (egui)
    crates/acd-mdo    bridge to the OpenMDAO optimizer (`acd-mdo` binary and library)
    python/           `acd_mdo` Python/OpenMDAO engine run by acd-mdo
    examples/         sample project files

MIT licensed.
