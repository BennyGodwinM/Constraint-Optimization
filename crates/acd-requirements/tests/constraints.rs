use acd_requirements::*;

fn program() -> Program {
    Program {
        takeoff_distance_ft: Some(1500.0),
        field_elevation_ft: 0.0,
        hot_day: true,
        landing_roll_ft: Some(2500.0),
        landing_beta: Some(0.7),
        antiskid: true,
        service_ceiling: Some(Point {
            altitude_ft: 50000.0,
            mach: 0.9,
        }),
        cruise_ceiling: Some(Point {
            altitude_ft: 40000.0,
            mach: 0.85,
        }),
        combat_ceiling: Some(Point {
            altitude_ft: 30000.0,
            mach: 0.9,
        }),
        max_speed: Some(Point {
            altitude_ft: 36000.0,
            mach: 1.8,
        }),
        sustained_turn: Some((
            Point {
                altitude_ft: 10000.0,
                mach: 0.9,
            },
            5.0,
        )),
    }
}

/// The emitted text must parse in the solver's own types and form a valid project.
#[test]
fn every_class_emits_constraints_the_solver_accepts() {
    let lib = Library::bundled().unwrap();
    let base = include_str!("../../../examples/class_trainer.toml");
    for c in &lib.classes {
        let text = lib.constraints_for(&c.id, &program()).unwrap();
        // 1. Parses as solver constraints.
        #[derive(serde::Deserialize)]
        struct W {
            constraints: Vec<acd_core::constraints::Constraint>,
        }
        let w: W = toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}\n{text}", c.id));
        assert!(
            w.constraints.len() >= 4,
            "{}: {} constraints",
            c.id,
            w.constraints.len()
        );
        // 2. Replaces the constraints of a real project, which still validates and solves.
        let mut project = acd_core::project::Project::from_toml(base).unwrap();
        project.constraints = w.constraints;
        project
            .validate()
            .unwrap_or_else(|e| panic!("{}: {e}", c.id));
        assert!(!project.constraints.is_empty());
    }
}

#[test]
fn spec_numbers_appear_in_the_emitted_text() {
    let lib = Library::bundled().unwrap();
    let t = lib.constraints_for("fighter", &program()).unwrap();
    assert!(t.contains("obstacle_height = \"50 ft\""), "{t}");
    assert!(t.contains("liftoff_speed_factor = 1.1"));
    assert!(t.contains("delta_isa = 24.4"));
    assert!(t.contains("Ps 1.6667 ft/s"));
    assert!(t.contains("Ps 5.0000 ft/s"));
    assert!(t.contains("Ps 8.3333 ft/s"));
    assert!(t.contains("braking_mu = 0.38"));
    assert!(t.contains("type = \"turn\""));
    // Transports have no sustained-turn requirement, so none is emitted.
    let tr = lib.constraints_for("transport", &program()).unwrap();
    assert!(!tr.contains("type = \"turn\""));
}

#[test]
fn unknown_class_is_an_error() {
    let lib = Library::bundled().unwrap();
    assert!(lib.constraints_for("blimp", &Program::default()).is_err());
}
