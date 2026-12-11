//! Physical-range validation at load (audit issue #95): each bad value is rejected with the field name.

use acd_core::project::Project;

fn example(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

fn rejects(name: &str, from: &str, to: &str, needle: &str) {
    let text = example(name);
    assert!(text.contains(from), "{from} not in {name}");
    let err = Project::from_toml(&text.replacen(from, to, 1))
        .expect_err(&format!("{to} must be rejected"))
        .to_string();
    assert!(err.contains(needle), "'{err}' should mention '{needle}'");
}

#[test]
fn unphysical_inputs_are_rejected_by_name() {
    rejects(
        "fighter.toml",
        "fraction = 0.97",
        "fraction = 1.97",
        "fraction must be in (0, 1]",
    );
    rejects(
        "fighter.toml",
        "fraction = 0.97",
        "fraction = -0.97",
        "fraction must be in (0, 1]",
    );
    rejects(
        "fighter.toml",
        "wing_mass_per_area = 32.0",
        "wing_mass_per_area = -32.0",
        "wing_mass_per_area",
    );
    rejects(
        "fighter.toml",
        "fuel_reserve_factor = 1.06",
        "fuel_reserve_factor = 0.5",
        "fuel_reserve_factor",
    );
    rejects(
        "fighter.toml",
        "cl_max_landing = 2.4",
        "cl_max_landing = 260.0",
        "aero.cl_max_landing",
    );
}

#[test]
fn propeller_efficiency_must_be_a_fraction() {
    let text = example("turboprop_trainer.toml");
    let bad = text.replacen("eta = ", "eta = 1.6 #", 1);
    assert_ne!(bad, text, "turboprop example has no eta line");
    let err = Project::from_toml(&bad)
        .expect_err("eta 1.6 must be rejected")
        .to_string();
    assert!(err.contains("propulsion.eta"), "{err}");
}

#[test]
fn every_example_still_loads() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_some_and(|x| x == "toml") {
            Project::from_toml(&std::fs::read_to_string(&path).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        }
    }
}
