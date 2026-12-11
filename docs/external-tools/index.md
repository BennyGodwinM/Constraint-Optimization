# External analysis tools

```{toctree}
:maxdepth: 1

../external-tools
plan
```

ACD is built in fidelity tiers. The current tier is closed-form: textbook constraint equations and
parametric weights. Higher tiers keep the same project and the same optimizer but replace parts of the
model with specialised analysis programs:

| Tool | What it adds | Used for |
|---|---|---|
| [ASWING](https://web.mit.edu/drela/Public/web/aswing/) | Aeroelastic analysis of flexible high-aspect-ratio wings and whole aircraft | Loads, flutter, trim of slender wings |
| [DUST](https://www.dust.polimi.it/) | Mid-fidelity aerodynamics (vortex particles, panels, lifting lines) | Drag polars and lift for unconventional layouts |
| [MBDyn](https://www.mbdyn.org/) | General multibody dynamics | Flexible-aircraft dynamics, control |
| [MYSTRAN](https://www.mystran.com/) | General-purpose finite-element solver | Airframe structural sizing |
| [CalculiX](http://www.calculix.de/) | Finite elements | Detailed structures |

:::{admonition} Planned
:class: planned
All of this page describes planned behaviour. None of these tools is called yet. ACD does not bundle
them: you install the programs you want and point the app to them. Their licences differ; check each.
:::

See [the plan](plan.md) for the intended design.
