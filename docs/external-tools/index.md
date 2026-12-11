# External analysis tools

```{toctree}
:maxdepth: 1

../external-tools
plan
```

ACD is built in fidelity tiers. The current tier is closed-form: textbook constraint equations and
parametric weights. Higher tiers keep the same project and the same optimizer but replace parts of the
model with specialised analysis programs:

| Tool | What it adds | Used for | Status |
|---|---|---|---|
| [ASWING](https://web.mit.edu/drela/Public/web/aswing/) | Aeroelastic analysis of flexible high-aspect-ratio wings and whole aircraft | Loads, flutter, trim of slender wings | {bdg-warning}`template only` |
| [DUST](https://www.dust.polimi.it/) | Mid-fidelity aerodynamics (vortex particles, panels, lifting lines) | Drag polars and lift for unconventional layouts | {bdg-warning}`template only` |
| [MBDyn](https://www.mbdyn.org/) | General multibody dynamics | Flexible-aircraft dynamics, control | {bdg-warning}`template only` |
| [MYSTRAN](https://www.mystran.com/) | General-purpose finite-element solver | Airframe structural sizing | {bdg-info}`partly verified` |
| [CalculiX](http://www.calculix.de/) | Finite elements | Detailed structures | {bdg-info}`partly verified` |

The hooks exist: `acd tools detect` finds installed programs, `acd tools run` sizes the project, writes the tool's input
deck and runs it, and the **Tools** tab does the same from the window. What is *verified* differs by tool. For CalculiX and MYSTRAN the app writes a
half-wing beam model and reads the results back (partly verified format). For ASWING, DUST and MBDyn it writes a **template deck**
with `@@FILL@@` markers: a skeleton you complete and check yourself before running, because those input formats could not be
verified without the programs. Nothing ever runs automatically.
ACD does not bundle any of them: you install the programs you want and point the app to them (a path in `[tools.<tool>]`, or the Tools tab).
Their licences differ; check each. The commands, settings and limits are in [Using the tools](../external-tools.md).

```{literalinclude} /_generated/short/tools-detect.txt
:language: text
```

See [the plan](plan.md) for the intended design.
