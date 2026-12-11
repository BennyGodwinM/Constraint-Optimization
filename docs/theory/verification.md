# Verification

A user guide is only as good as the code it describes. This page lists what has been checked,
against what, and what has not.

## Checked against the textbooks

| Model | Reference | Check |
|---|---|---|
| Jet lapse: high-bypass, low-bypass mixed-flow (maximum and military), turbojet (maximum and military) | {cite:t}`mattingly2002`, Section 2.3.2, Eqs. 2.52 to 2.55 | Every coefficient compared with the book; unit-tested against hand evaluation at M 0.9, 10 km |
| Takeoff ground roll | {cite:t}`mattingly2002`, Case 6, Eqs. 2.23 to 2.26 | Closed-form inversion for $T/W$ verified by numerically integrating $V\,dV/ds$ in a unit test |
| Master equation | {cite:t}`mattingly2002`, Chapter 2 | The cruise minimum is compared with the analytic result $2\sqrt{K_1C_{D0}}/\alpha$ (unit test) |
| Atmosphere | {cite:t}`ussa1976` | Sea-level values and the 11 km tropopause in unit tests |
| Breguet range and endurance | Any performance text | Hand calculation in unit tests (`breguet_matches_hand_calc`, `loiter_uses_max_ld`) |

## Checked between the two engines

The Python engine used by `acd-mdo` mirrors the Rust engine line for line. **Golden-file tests**
hold the Python physics to $10^{-12}$ of the Rust output on both example projects, and every
`acd-mdo` run compares its optimum with the Rust optimum ("vs Rust"). After a change to the Rust
physics, `python python/tools/update_golden.py` regenerates the golden files and the tests tell
you when the two engines disagree.

## Checked against theory

* The optimizer's derivatives against central finite differences (printed at every run).
* The Lagrange-multiplier sensitivities against re-optimization with perturbed inputs.
* The KKT residual at the optimum.
* A consistency check that weights sum to the takeoff weight.

## Not yet verified

:::{warning}
* The **piston power-lapse** model ($\sigma - (1-\sigma)/7.55$) is from the Gudmundsson
  form and is still to be checked against the textbooks.
* The weight closure is a placeholder, not a validated predictive model.
* Constraint forms other than takeoff and the lapse models have been checked for internal
  consistency, not yet against worked examples of each book.
* The documented *typical ranges* of inputs in this guide are rough and need the same
  chapter-by-chapter verification.
:::

The project's research brief (`docs/research-brief.md` in the repository) tracks each item and
marks equations written from memory as **VERIFY** until they have been read in the book.
