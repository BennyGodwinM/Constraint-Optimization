# The master equation

Cruise, sustained turns, climbs, specific-excess-power points and ceilings can all be written
as one equation for the thrust loading required at a given wing loading. This is the *master
equation* of constraint analysis, in the form of {cite:t}`mattingly2002` (Chapter 2), which follows
the same structure as {cite:t}`nicolai2010` (Chapters 3 and 6).

## Derivation

Take an aircraft of weight $W = \beta W_\text{TO}$ in quasi-steady flight with load factor $n$,
speed $V$, and total thrust $T = \alpha T_\text{SL}$ approximately along the flight path (small
angle of attack). The energy equation gives specific excess power

$$P_s \equiv \frac{(T - D)\,V}{W} = \frac{dh}{dt} + \frac{V}{g}\frac{dV}{dt},$$

so

$$\frac{T}{W} = \frac{D}{W} + \frac{P_s}{V}.$$

Lift balances the load factor, $L = nW$, so $C_L = nW/(qS) = n\beta (W_\text{TO}/S)/q$. With the
drag polar $C_D = K_1 C_L^2 + K_2 C_L + C_{D0} + C_{DR}$ (the extra $C_{DR}$ covers stores, gear
and trim drag), $D/W = qS\,C_D/W$, and converting $T/W$ at the flight condition back to the sea-level
static thrust loading at takeoff weight gives

:::{math}
:label: eq-master
\frac{T_\text{SL}}{W_\text{TO}}
= \frac{\beta}{\alpha}\left[\frac{q}{w}
\left(K_1\Bigl(\frac{n\,w}{q}\Bigr)^{2}
+ K_2\,\frac{n\,w}{q} + C_{D0} + C_{DR}\right)
+ \frac{P_s}{V}\right],
\qquad w \equiv \beta\,\frac{W_\text{TO}}{S}.
:::

This is implemented as `thrust_to_weight_inst` in the Rust engine, mirrored line for line in
`physics.py`.

## Special cases

| Constraint | $n$ | $P_s$ | Notes |
|---|---|---|---|
| Cruise | 1 | 0 | Steady level flight at $V$ |
| Sustained turn | $n>1$ | 0 | $n = 1/\cos\phi$ for a level turn at bank angle $\phi$; turn rate $\dot\psi = g\sqrt{n^2 - 1}/V$ |
| Climb | 1 | $dh/dt$ (rate of climb) | Steady climb at constant speed |
| Specific excess power | $n$ | $P_s$ | Acceleration and climb together |
| Service ceiling | 1 | 100 ft/min (0.5 m/s) | Climb constraint at ceiling altitude |
| Absolute ceiling | 1 | 0 | A cruise constraint at ceiling altitude |

The speed is given as a Mach number or a true airspeed; the dynamic pressure is
$q = \tfrac12\rho(h)V^2$ at the constraint's altitude.

## Anatomy of a cruise constraint

With $n = 1$, $P_s = 0$ and $K_2 = 0$, the equation reduces to two competing terms:

$$\frac{T}{W} = \underbrace{\frac{q\,C_{D0}}{W/S}}_{\text{parasite}} + \underbrace{\frac{K_1\,W/S}{q}}_{\text{induced}}.$$

The parasite term falls with wing loading; the induced term rises. Their sum has a minimum at

$$\left(\frac{W}{S}\right)_\text{opt} = q\sqrt{\frac{C_{D0}}{K_1}},\qquad
\left(\frac{T}{W}\right)_\text{min} = 2\sqrt{K_1 C_{D0}}\ \Big/\ (\alpha/\beta),$$

the point of maximum $L/D$.

:::{figure} /_static/figures/theory-cruise-anatomy.png
:alt: Parasite and induced terms of the cruise constraint and their sum
:name: fig-cruise-anatomy

The two terms of a cruise constraint at Mach 0.85 and 30,000 ft, with $C_{D0} = 0.02$ and $K_1 =
0.12$. The minimum of the sum is at the wing loading of maximum $L/D$.
:::

This closed form is also the unit test that checks the implementation
(`cruise_minimum_matches_theory`): the engine's value at the optimum equals
$2\sqrt{K_1C_{D0}}/\alpha$ to $10^{-9}$.

## Propeller aircraft

For a propeller aircraft, the thrust at speed $V$ is power over speed times efficiency,
$T = \eta P/V$, so the required **power loading** is

$$\frac{P_\text{SL}}{W_\text{TO}} = \frac{T_\text{SL}}{W_\text{TO}}\cdot\frac{V}{\eta}$$

with $T_\text{SL}/W_\text{TO}$ from {eq}`eq-master` evaluated with the **power** lapse. The
vertical axis of the diagram is then $P/W$ in W/N (1 W/N is about 0.006 hp/lbf).

## Limits of the equation

* It is a point-performance equation. Time to climb, accelerations and range are not included;
  the mission module covers fuel.
* The polar is parabolic in $C_L$: no compressibility drag rise. For transonic and supersonic
  constraints, make `cd0` and `k1` the values *at that Mach number* by using a separate
  $C_{DR}$ (`cdr`) for the constraint, for example wave drag from a separate estimate.
* Load factor $n$ is applied to $C_L$ only; its effect on weight (structure) is out of scope.
