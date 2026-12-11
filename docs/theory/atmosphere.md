# Atmosphere

ACD uses the International Standard Atmosphere (ISA) from 0 to 32 km geopotential altitude
{cite:p}`ussa1976,iso2533`. Altitudes outside that range are clamped. It is implemented in closed
form: no tables.

## Layers

| Layer | Altitude | Temperature | Pressure |
|---|---|---|---|
| Troposphere | 0 to 11 km | $T = T_0 - L h$ with $L = 6.5\ \text{K/km}$ | $p = p_0 (T/T_0)^{g/(LR)}$ |
| Isothermal | 11 to 20 km | $T = 216.65\ \text{K}$ | $p = p_{11}\exp\!\bigl(-g(h-11000)/(RT)\bigr)$ |
| Lower stratosphere | 20 to 32 km | $T = 216.65 + 0.001(h - 20000)$ | $p = p_{20}\,(T/T_{20})^{-g/(0.001 R)}$ |

with $T_0 = 288.15$ K, $p_0 = 101{,}325$ Pa, $R = 287.05287$ J/(kg K), $\gamma = 1.4$ and
$g_0 = 9.80665$ m/s². Density follows from $\rho = p/(RT)$ and the speed of sound from
$a = \sqrt{\gamma R T}$.

:::{figure} /_static/figures/theory-isa.png
:alt: Temperature, pressure and density ratios against altitude
:name: fig-isa

The three ISA ratios used by the lapse models, computed by the same function as the app.
:::

## Ratios

The lapse models are written in terms of ratios to sea level:

$$\theta = T/T_0,\qquad \delta = p/p_0,\qquad \sigma = \rho/\rho_0 .$$

Total (stagnation) ratios at flight Mach number $M$ include the ram rise of an isentropic
compression:

$$\theta_0 = \theta\,(1 + 0.2 M^2),\qquad \delta_0 = \delta\,(1 + 0.2 M^2)^{3.5}.$$

Standard-day conditions only. Hot-day and cold-day offsets ($\Delta T_\text{ISA}$) are
{bdg-warning}`planned`; until then, use the `throttle_ratio` input to model an engine whose
temperature limit bites on a hot day.
