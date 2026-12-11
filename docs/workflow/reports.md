# Reports and output files

## The HTML buildup report

`acd run --out DIR` writes `report.html`: a self-contained page (no network, no scripts needed
to read it) with the constraint diagram, the design point, the weight buildup, the mission table
and the constraint margins. `acd-mdo run --out DIR` writes `mdo_report.html`, which adds the active
set with multipliers, the derivative check, the sensitivities and any Pareto or parametric
studies.

:::{figure} /_static/screenshots/report-fighter-full.png
:alt: The complete HTML report for the fighter
:class: screenshot
:name: fig-report-full

`report.html` for the fighter project, full page.
:::

:::{figure} /_static/screenshots/mdo-report-trainer-top.png
:alt: The OpenMDAO report for the turboprop trainer
:class: screenshot

`mdo_report.html` for the turboprop trainer, with the constraint diagram and optimizer
analysis.
:::

## Data files

| File | Contents | Use it for |
|---|---|---|
| `solution.json` | Everything from the Rust engine: curve, surface, design point, per-constraint margins | Your own scripts and plots |
| `curve.csv` | Wing loading, required loading, driving constraint, objective along the envelope | Plotting the diagram in Excel or Python |
| `surface.csv` | The objective over the (W/S, loading) grid | 3D plots; empty where infeasible |
| `mdo.json` | Everything from the optimizer, including every sensitivity | Programmatic post-processing |
| `mdo_constraints.csv` | Each constraint: value, active flag, multiplier, margin | Tables in reports |
| `mdo_sensitivities.csv` | Each input: derivative and elasticity | Tornado charts |
| `mdo_pareto.csv`, `mdo_parametric.csv` | The study results | Trade plots |

All values in the files are **SI** regardless of the display units; see [Units](../reference/units.md).

## PDF and Excel reports

:::{admonition} Planned
:class: planned
The final report will also be offered as PDF and Excel (`.xlsx`) with the same sections as the
HTML report, as LaTeX source, and as Markdown, selectable by option. Today, open the
HTML report and print it to PDF from your browser, and load the CSV files into Excel.
:::

## Plot your own figures

Everything in the plots in this guide was made from these output files with a short Python
script ([`docs/tools/make_figures.py`](https://github.com/BennyGodwinM/Constraint-Optimization/blob/main/docs/tools/make_figures.py)).
For example, to redraw the envelope in Python:

```python
import json
import matplotlib.pyplot as plt

s = json.load(open("out/solution.json"))
ws = [c["ws"] for c in s["curve"]]            # N/m^2
req = [c["required"] for c in s["curve"]]     # T/W (None where infeasible)
plt.plot(ws, [r if r is not None else float("nan") for r in req])
d = s["design"]
plt.plot([d["ws"]], [d["loading"]], "o")
plt.show()
```
