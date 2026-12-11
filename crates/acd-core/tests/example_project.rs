use acd_core::{solve, Project};

const EXAMPLE: &str = include_str!("../../../examples/fighter.toml");

#[test]
fn example_solves_to_a_consistent_design_point() {
    let p = Project::from_toml(EXAMPLE).unwrap();
    let s = solve(&p);
    let d = s.design.expect("example must have a feasible design");
    // Buildup closes.
    let s0 = &d.sized;
    assert!((s0.payload + s0.fuel + s0.empty - s0.w0).abs() < 1e-6 * s0.w0);
    // Design point sits on the constraint boundary and respects the wing-loading ceiling.
    let worst = d
        .per_constraint
        .iter()
        .filter_map(|(_, v)| *v)
        .fold(0.0_f64, f64::max);
    assert!((worst - d.loading).abs() < 1e-9);
    assert!(d.ws <= s.wing_loading_limit * 1.0001);
    // Nothing on the sampled boundary beats the refined optimum (allowing solver tolerance).
    for c in &s.curve {
        if let Some(o) = c.objective {
            assert!(
                o >= d.objective * (1.0 - 1e-6),
                "ws={} obj={} < {}",
                c.ws,
                o,
                d.objective
            );
        }
    }
}

#[test]
fn heavier_payload_gives_heavier_aircraft() {
    let mut p = Project::from_toml(EXAMPLE).unwrap();
    let w1 = solve(&p).design.unwrap().sized.w0;
    p.masses.payload.0 *= 1.2;
    let w2 = solve(&p).design.unwrap().sized.w0;
    assert!(w2 > w1);
}

#[test]
fn impossible_requirements_report_no_design() {
    let mut p = Project::from_toml(EXAMPLE).unwrap();
    p.masses.engine_specific = 0.5; // engines heavier than the aircraft can carry
    assert!(solve(&p).design.is_none());
}

#[test]
fn bad_unit_is_rejected_with_message() {
    let bad = EXAMPLE.replace("\"1500 ft\"", "\"1500 kg\"");
    let e = Project::from_toml(&bad).unwrap_err().to_string();
    assert!(e.contains("not a Length"), "{e}");
}

#[test]
fn method_overlay_is_parallel_ordered_and_mattingly_is_unchanged() {
    use acd_core::{solve_methods, Method};
    let p = Project::from_toml(EXAMPLE).unwrap();
    assert_eq!(p.method, Method::Mattingly);
    let base = solve(&p);
    let all = solve_methods(&p, &Method::ALL);
    assert_eq!(
        all.iter().map(|(m, _)| *m).collect::<Vec<_>>(),
        Method::ALL.to_vec()
    );
    let m = &all[0].1;
    assert_eq!(m.curve.len(), base.curve.len());
    for (a, b) in m.curve.iter().zip(&base.curve) {
        assert_eq!(a.required.map(f64::to_bits), b.required.map(f64::to_bits));
        assert_eq!(a.per_constraint.len(), b.per_constraint.len());
    }
    // Other methods produce curves with the same constraint ordering.
    for (_, s) in &all[1..] {
        assert_eq!(s.constraint_names, base.constraint_names);
        assert_eq!(
            s.curve[0].per_constraint.len(),
            base.curve[0].per_constraint.len()
        );
    }
}
