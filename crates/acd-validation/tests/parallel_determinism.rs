//! The engine must give bit-identical answers on 1 thread and on many: the solve, surface and
//! method-overlay paths are parallel (rayon) and the validation results must not depend on how
//! many cores the machine has.

use acd_core::{solve, solve_methods, Method, Project};

const FIGHTER: &str = include_str!("../../../examples/fighter.toml");

fn on(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap()
}

#[test]
fn solve_is_identical_on_1_and_many_threads() {
    let p = Project::from_toml(FIGHTER).unwrap();
    let one = on(1).install(|| serde_json::to_string(&solve(&p)).unwrap());
    for n in [2, 4, 8] {
        let many = on(n).install(|| serde_json::to_string(&solve(&p)).unwrap());
        assert_eq!(one, many, "solve differs between 1 and {n} threads");
    }
}

#[test]
fn method_overlay_is_identical_on_1_and_many_threads() {
    let p = Project::from_toml(FIGHTER).unwrap();
    let render = |s: Vec<(Method, acd_core::Solution)>| {
        serde_json::to_string(&s.iter().map(|(m, s)| (m.label(), s)).collect::<Vec<_>>()).unwrap()
    };
    let a = on(1).install(|| render(solve_methods(&p, &Method::ALL)));
    let b = on(8).install(|| render(solve_methods(&p, &Method::ALL)));
    assert_eq!(a, b);
}
