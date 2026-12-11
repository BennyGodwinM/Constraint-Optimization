# Active constraints

**Question.** Which requirement should I negotiate first?

Run the optimizer and read the multipliers:

```console
$ acd-mdo run examples\turboprop_trainer.toml
```

```{literalinclude} /_generated/turboprop_trainer/mdo.txt
:language: text
```

**Reading it.** Two constraints are active at the trainer's optimum: the **cruise at 280 kt**
(λ = 869) and the **75 kt stall** (λ = 3,638). A bigger multiplier is a bigger lever: the stall
speed requirement is more than four times as expensive per unit as the cruise speed. The
`top drivers` confirm it: `Stall 75 kt: speed` has elasticity −3.5 (a 1 % higher allowed stall speed
saves 3.5 % weight) while `cl_max_clean` is −1.7.

Constraints with λ = 0 are inactive and can be changed freely within their margin
(`mdo_constraints.csv`, column `margin_percent`).

:::{figure} /_static/figures/diagram-turboprop_trainer.png
:alt: Constraint diagram of the turboprop trainer
:name: fig-diagram-trainer-short

The trainer's diagram: the design point sits where the cruise curve meets the stall limit (dashed).
:::
