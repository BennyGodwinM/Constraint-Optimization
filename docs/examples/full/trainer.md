# Turboprop trainer

**Project file:** `examples\turboprop_trainer.toml`

A two-seat turboprop trainer. This is a *propeller* aircraft, so the sizing axis is **power loading**
$P/W$ in W/N rather than $T/W$.

## Requirements

| Requirement | Value |
|---|---|
| Crew (payload) | 450 kg |
| Takeoff ground roll | 1,800 ft |
| Landing ground roll | 1,800 ft |
| Stall speed | 75 kt |
| Cruise | 280 kt at 15,000 ft (90 % weight) |
| Climb | 3,000 ft/min at sea level, 150 kt |
| Sustained turn | 3 g at 200 kt, 10,000 ft |
| Mission | 300 nmi transit at 260 kt, 1 h in the training area, 300 nmi return |

## The project file

```{literalinclude} ../../../examples/turboprop_trainer.toml
:language: toml
:caption: examples/turboprop_trainer.toml
```

Key differences from a jet project:

* `kind = "propeller"` with `eta = 0.82` and `lapse = "pressure_ratio"` (turboprop: power falls with
  total pressure).
* `engine_specific = 450` is in **W per N of installed engine weight**, about 4.4 kW/kg.
* `sfc` values are the *equivalent TSFC* at the mission speed (see
  [Mission and fuel](../../theory/mission.md)).

## Result

```{literalinclude} /_generated/turboprop_trainer/run-si.txt
:language: text
:caption: acd run examples\turboprop_trainer.toml --units si
```

The design point is 2,094 kg (4,617 lb), at W/S = 1,368 N/m² (28.6 psf) and P/W = 40.1 W/N (about
0.24 hp/lb).

:::{figure} /_static/figures/diagram-turboprop_trainer.png
:alt: Constraint diagram of the turboprop trainer
:name: fig-ex-trainer-diagram

The trainer's diagram. The design point is at the corner where the cruise requirement (the envelope) meets the
stall limit (dashed).
:::

**What the diagram says.** Two constraints are active at the same time: the 75 kt stall limits the wing loading
from above, and the 280 kt cruise sets the power. Raising the wing loading would save weight but the stall limit forbids it;
lowering it only adds induced drag in cruise. This is the textbook picture of a **stall-limited** design.

## Optimizer analysis

```{literalinclude} /_generated/turboprop_trainer/mdo.txt
:language: text
```

* The multipliers: stall λ = 3,638, cruise λ = 869. Per unit of normalised requirement, the stall
  requirement is more than 4 times as costly as the cruise speed.
* Top sensitivities: stall speed −3.5, `cl_max_clean` −1.7, `fixed_fraction` +1.4, `cd0` +1.15,
  cruise speed +1.05.

:::{figure} /_static/figures/sensitivities-turboprop_trainer.png
:alt: Elasticities for the trainer
:name: fig-ex-trainer-sens

The trainer: stall speed and clean CLmax dominate the weight.
:::

## Parametric studies

The project's `[mdo]` table asks for two studies:

```toml
parametric = [
  { param = "constraints.2.speed", values = ["65 kt", "70 kt", "75 kt", "80 kt", "85 kt", "90 kt"] },
  { param = "constraints.3.speed", lower = "240 kt", upper = "300 kt", points = 7 },
]
```

:::{figure} /_static/figures/parametric-turboprop_trainer-0.png
:alt: Optimum weight against stall speed
:name: fig-ex-trainer-stall

Optimum takeoff weight and power loading against the stall-speed requirement.
:::

The first plot is dramatic. Allowing a stall speed of **90 kt instead of 75 kt** reduces the optimum
takeoff weight from 4,617 lb to 3,221 lb (−30 %), and requiring **65 kt** raises it to 10,963 lb
(+137 %). The stall speed is the single strongest requirement of the design. At 85 kt and above, the
active constraint switches from cruise to the 3 g turn: the power loading rises with the larger wing
because the turn's induced drag grows with wing loading. The stall-limited region ends.

:::{figure} /_static/figures/parametric-turboprop_trainer-1.png
:alt: Optimum weight against cruise speed
:name: fig-ex-trainer-cruise

Optimum takeoff weight and power loading against the cruise-speed requirement.
:::

The cruise-speed study shows a **flat region**: below about 135 m/s (260 kt), the weight is
constant, because the 3 g turn is the active constraint there and cruise has a margin. From 270 kt up, cruise
takes over and weight grows by about 2 % per 5 kt (2,021 kg at 270 kt, 2,274 kg at 300 kt).

## In the app

Load the trainer with the **Load** box (`examples/turboprop_trainer.toml`). Its `engine_specific = 450` W/N is far above the slider's
travel, and the sliders keep it unchanged.

:::{figure} /_static/screenshots/ui-diagram-trainer.png
:alt: The turboprop trainer in the app
:class: screenshot

The turboprop trainer in the desktop app. The vertical axis is P/W because the project is propeller-driven.
:::
