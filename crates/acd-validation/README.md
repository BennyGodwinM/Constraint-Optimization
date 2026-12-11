# acd-validation

Regression tests that reproduce worked examples from the textbooks and check `acd-core` against
the printed numbers. Run: `cargo test -p acd-validation`.

| File | Source | Status |
|---|---|---|
| `mattingly_aaf.rs` | Mattingly, Heiser & Pratt, *Aircraft Engine Design* 2e, ch. 2 AAF example pp. 40-54: lapse tables, supercruise, 1.6 M and 0.9 M turns, acceleration, max Mach, Ps | passing, 1 % tolerance |
| `mattingly_takeoff.rs` | same, Case 5/6 takeoff pp. 42-43, 50 | book tables reproduced by closed form; engine checked on ISA day |
| `aaf_design_point.rs` | same, Sec. 2.4.2, design point 1.25 / 64 psf | passing |
| `sadraey_example_4_4.rs` | Sadraey, *Aircraft Design: A Systems Engineering Approach*, Ex. 4.4 stall limit | passing |
| `parallel_determinism.rs` | 1 vs 2/4/8 threads give bit-identical results | passing |
| `torenbeek_ch9.rs` | Torenbeek 2013 ch. 9 internal relations (the chapter prints no numeric example) | passing |
| `pending_books.rs` | Raymer ch. 5/6, Nicolai ch. 3/4, Roskam Part I/VII | `#[ignore]` stubs: the Drive connector cannot deliver those pages |

Known gaps in the engine found by this suite (not test failures): no ISA temperature offset (the
book's takeoff and landing are 100 F hot day); the landing roll is a simplified decel model, not
Mattingly Case 7 (free roll plus braking plus drag chute); obstacle-clearance takeoff (Eqs. 2.27-2.30).

Benchmarks: `cargo bench -p acd-bench` (Criterion, per thread count) and
`cargo run --release -p acd-bench --bin scaling` (table of ms per thread count; CI budget 16 ms).
