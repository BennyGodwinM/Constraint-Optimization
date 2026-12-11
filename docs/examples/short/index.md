# Short examples

```{toctree}
:maxdepth: 1

change-a-requirement
change-the-objective
cost-of-drag
high-lift
payload-growth
engine-lapse
active-constraints
tradeoff-curve
parametric-study
free-a-design-variable
optimizer-choice
compare-methods
layouts-and-weights
start-from-a-class
```

All of these start from `examples\fighter.toml` (the baseline: minimum takeoff weight 9,760 lb at
71.3 psf and T/W 0.883, takeoff-driven).

| Recipe | Question it answers |
|---|---|
| [Change a requirement](change-a-requirement.md) | What happens to the design if the takeoff run doubles? |
| [Change the objective](change-the-objective.md) | How does the design point move for fuel, empty weight or wing area? |
| [The cost of drag](cost-of-drag.md) | What is a 30 % worse $C_{D0}$ worth? |
| [High-lift devices](high-lift.md) | What does CLmax in takeoff buy? |
| [Payload growth](payload-growth.md) | Why does weight not scale like payload... in practice? |
| [Engine lapse](engine-lapse.md) | What does a throttle-ratio limit cost? |
| [Active constraints](active-constraints.md) | Which requirement should I attack first? |
| [A trade-off curve](tradeoff-curve.md) | How much weight does an engine size reduction cost? |
| [A parametric study](parametric-study.md) | How does the optimum change as an input sweeps? |
| [Free a design variable](free-a-design-variable.md) | What does letting CLmax vary buy, and where does it stop? |
| [Optimizer choice](optimizer-choice.md) | Do different optimizers agree? |
| [Compare constraint methods](compare-methods.md) | How much do Mattingly, Torenbeek and Loftin disagree? |
| [Compare weight models and layouts](layouts-and-weights.md) | What do a canard, flying wing or statistical empty weight do? |
| [Start from an aircraft class](start-from-a-class.md) | How do I get a first design from payload and range? |
