# Propulsion lapse

The **lapse** $\alpha = T/T_\text{SL}$ is installed thrust (or shaft power) at altitude and
Mach number divided by the sea-level static value. It enters the master equation in the
denominator. ACD has five jet and propeller models.

## Jet engines

The models come from {cite:t}`mattingly2002` (Section 2.3.2, Eqs. 2.52 to 2.55) and are written in
terms of the **total** ratios $\theta_0$ and $\delta_0$ of the
[atmosphere page](atmosphere.md) and the **throttle ratio** $TR$, the largest $\theta_0$ at which the
engine still produces its sea-level rated thrust (above it, the turbine temperature limit forces
a throttle-back).

:::{list-table}
:header-rows: 1
:widths: 22 38 40

* - `kind`
  - $\theta_0 \le TR$
  - $\theta_0 > TR$
* - `high_bypass`
  - $\delta_0\,(1 - 0.49\sqrt{M})$
  - $\delta_0\Bigl[1 - 0.49\sqrt{M} - \dfrac{3(\theta_0 - TR)}{1.5 + M}\Bigr]$
* - `low_bypass_max` (afterburning, maximum)
  - $\delta_0$
  - $\delta_0\Bigl[1 - \dfrac{3.5(\theta_0 - TR)}{\theta_0}\Bigr]$
* - `low_bypass_dry` (military power)
  - $0.6\,\delta_0$
  - $0.6\,\delta_0\Bigl[1 - \dfrac{3.8(\theta_0 - TR)}{\theta_0}\Bigr]$
* - `turbojet`, maximum
  - $\delta_0\bigl[1 - 0.3(\theta_0 - 1) - 0.1\sqrt{M}\bigr]$
  - same bracket $- \dfrac{1.5(\theta_0 - TR)}{\theta_0}$
* - `turbojet`, `military = true`
  - $0.8\,\delta_0\bigl(1 - 0.16\sqrt{M}\bigr)$
  - $0.8\,\delta_0\Bigl[1 - 0.16\sqrt{M} - \dfrac{24(\theta_0 - TR)}{(9 + M)\theta_0}\Bigr]$
:::

:::{figure} /_static/figures/theory-lapse.png
:alt: Thrust lapse against Mach number at six altitudes for four engine types
:name: fig-lapse

Lapse against Mach number at six altitudes. Note the sharp drop in the military-power and
afterburning models above their throttle ratio: the engine is temperature-limited at high Mach
number.
:::

Defaults: $TR = 1.07$ for high-bypass, $1.0$ for the others. These are the values of the book's
examples; use the manufacturer's value when you have it. The models are
sea-level-static-normalised, so `engine_specific` is installed thrust-to-weight *at sea level
static*.

## Propeller engines

Propeller aircraft are sized on **power** loading $P/W$, with propeller efficiency $\eta$ applied
at each constraint (`eta`). Two power-lapse models:

| `lapse` | Model | Use for |
|---|---|---|
| `piston` | $\alpha = \sigma - \dfrac{1 - \sigma}{7.55}$ | Naturally aspirated piston engines (Gudmundsson form; verify against {cite:t}`gudmundsson2014` and {cite:t}`raymer2018` Chapter 13 for your engine) |
| `pressure_ratio` | $\alpha = \delta_0$ | A simple turboprop estimate: power proportional to total pressure |

:::{figure} /_static/figures/theory-prop-lapse.png
:alt: Power lapse models for propeller engines against altitude
:name: fig-prop-lapse

Propeller power lapse against altitude. The piston model depends on density ratio only; the
pressure-ratio model also depends on Mach number through the ram rise.
:::

The book's turboprop thrust model (Eq. 2.56) is **not** used: the app sizes propeller aircraft
on power. Turbocharged engines with a critical altitude (flat-rated up to some altitude) are
{bdg-warning}`planned`; until then, use `pressure_ratio` as an approximation, or lower `eta` to
absorb the difference.

## Engine decks

:::{admonition} Planned
:class: planned
Tabulated engine decks (thrust and fuel flow against Mach number and altitude), including
user-supplied files and installed-thrust corrections (inlet recovery, bleed, power extraction,
{cite:t}`raymer2018` Chapter 13; {cite:t}`nicolai2010` Chapter 16), will replace the closed-form lapse
where you have real data.
:::
