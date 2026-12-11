use acd_core::{solve, solve_methods, Method, Project};
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

const FIGHTER: &str = include_str!("../../../examples/fighter.toml");

fn pool(n: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .unwrap()
}

fn bench(c: &mut Criterion) {
    let max = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let mut threads = vec![1usize];
    let mut t = 2;
    while t < max {
        threads.push(t);
        t *= 2;
    }
    if max > 1 {
        threads.push(max);
    }
    let base = Project::from_toml(FIGHTER).unwrap();
    // Slider-drag size (default sweep) and a dense surface for the 3D plot.
    let mut dense = base.clone();
    dense.sweep.n_ws = 800;
    dense.sweep.n_loading = 300;
    let mut live = base.clone();
    live.sweep.n_ws = 120;
    live.sweep.n_loading = 40;

    for (name, p) in [
        ("live_120x40", &live),
        ("default_400x100", &base),
        ("dense_800x300", &dense),
    ] {
        let mut g = c.benchmark_group(format!("solve/{name}"));
        for &n in &threads {
            let pl = pool(n);
            g.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, _| {
                b.iter(|| pl.install(|| solve(p)))
            });
        }
        g.finish();
    }
    let mut g = c.benchmark_group("solve_methods/all_3_default");
    for &n in &threads {
        let pl = pool(n);
        g.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, _| {
            b.iter(|| pl.install(|| solve_methods(&base, &Method::ALL)))
        });
    }
    g.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
