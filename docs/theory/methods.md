# Methods and perspectives

Constraint analysis was developed in several textbooks with slightly different equations,
assumptions and empirical data. Designers cross-check the methods, so ACD can **overlay them on one
diagram**. This page says what each source contributes, what ACD implements and what it does not.
Chapter and equation numbers are from the editions in the [bibliography](../bibliography.md).

## How methods work in ACD

`method = "mattingly" | "torenbeek" | "loftin" | "raymer" | "nicolai"` in the project file (or **Method** in the sidebar)
selects the formulation for the main curves, and **Overlay methods on the diagram** draws several at
once (`solve_methods` in the library). A method overrides only the constraint kinds for which its source
gives a closed-form expression; every other constraint (cruise, turn, climb, specific excess power,
ceiling, stall) uses the Mattingly master equation, so every method yields a complete diagram. The
overrides are takeoff and landing, and only for jets: a propeller aircraft falls back to the master
equation for those too.

| Method | Overrides | Status |
|---|---|---|
| Mattingly | none: it *is* the master equation | {bdg-success}`implemented` |
| Torenbeek | takeoff ground run (Eq. 9.19), landing wing-loading ceiling (Eqs. 9.25, 9.26) | {bdg-success}`implemented` (jets) |
| Loftin / Scholz | takeoff (Eq. 5.10), landing (Eqs. 5.5, 5.6) | {bdg-success}`implemented` (jets) |
| Raymer | takeoff by the takeoff parameter (Ch. 5, Fig. 5.4 digitised, Eqs. 5.8/5.9), landing (Eq. 5.11) | {bdg-success}`implemented` (takeoff line fits are about 5 to 10 % accurate) |
| Nicolai and Carichner | takeoff (Ch. 6, Eq. 6.3), landing (Eq. 6.5) | {bdg-success}`implemented` (jets; propellers use the master equation) |
| Roskam Part I | takeoff (FAR 23 props Eqs. 3.2 to 3.6, FAR 25 jets Eq. 3.8), landing (Eqs. 3.14, 3.16) | {bdg-success}`implemented` (climb, cruise and military ground run use the master equation) |

Raymer, Nicolai & Carichner and Roskam Part I were implemented from their book text (equations checked on the
rendered pages, with the page offsets noted in the code); no coefficient is written from memory.

## Mattingly, Heiser and Pratt: *Aircraft Engine Design* {bdg-success}`implemented`

The master equation {eq}`eq-master`, the Case 6 takeoff roll, the landing and stall limits and the
jet lapse models ({cite:t}`mattingly2002`, Chapter 2). Its design emphasis is the *engine* matched to the
*aircraft*, so the thrust-lapse and throttle-ratio models are the most careful of the books. ACD's jet lapse
models and takeoff roll were checked against it equation by equation; see [Verification](verification.md).

## Torenbeek: *Advanced Aircraft Design* {bdg-success}`implemented` for takeoff and landing

Chapter 9 of {cite:t}`torenbeek2013` is for subsonic civil transports. It expresses the takeoff
constraint through **span loading** $W/b^2$ rather than wing loading. With the induced-drag factor
$1/(\pi A E)$ equal to the project's $K_1$, the span-loading term $W/(b^2\pi E)$ equals $(W/S)\,K_1$, which is how ACD
evaluates it on the wing-loading axis. The takeoff thrust loading at $V_2$ (Eq. 9.19) is

$$
\frac{T_{V2}}{W_{TO}} = 1.15\sqrt{\frac{W/b^2}{(k_D - 1/N)\,L_{TO}\,k_T\,\rho\,g\,\pi E}}
 + \frac{2h_{TO}}{(k_D - 1/N)\,L_{TO}},
\qquad k_D = 1 - \frac{C_0\,W_{TO}}{T_{V2}}\;\text{(Eq. 9.13)}
$$

with $N$ the number of engines, $L_{TO}$ the takeoff field length, $C_0$ the zero-lift drag in the takeoff
configuration, $k_T$ the takeoff-run force factor and $2h_{TO}$ twice the 35 ft obstacle height
(42 m for $h_{TO} = 21$ m). The project file has no engine count, so ACD uses the book's values where it gives
one: $N = 2$, $k_T = 0.85$ ("order of magnitude 0.85"), $h_{TO} = 21$ m, and $C_{L2} = 0.786\,C_{L\max}$ from $V_2 = 1.2V_S$.
Thrust lapse is evaluated at $V_2$.

Landing (Eqs. 9.25 and 9.26) gives the factored landing field length from the approach speed and the mean
deceleration, and from it a wing-loading ceiling:

$$
L_{LF} = 250\,\text{m} + \frac{V_\text{APP}^2}{2g}\left(\frac{1.56}{a_\text{av}/g} + 1.07\right),
\qquad \frac{W_L}{S} \le 0.335\,\rho\,V_\text{APP}^2\,C_{L\max}.
$$

The second-segment one-engine-out climb (Eq. 9.7) is implemented as a function and unit-tested, but it is
not reachable from a constraint kind because the project has no engine-out gradient constraint.

## Loftin and Scholz {bdg-success}`implemented` for takeoff and landing

{cite:t}`loftin1980` regressions as presented in Scholz's *Aircraft Design* lecture notes (HAW Hamburg), Chapter 5.
They are statistical fits for jet aircraft, in SI:

$$
\frac{m_\text{MTO}}{S} = \frac{k_L\,\sigma\,C_{L\max,L}\,s_\text{LFL}}{m_\text{ML}/m_\text{MTO}}\;(k_L = 0.107\ \text{kg/m}^3),
\qquad
\frac{T_\text{TO}}{m g} = \frac{k_\text{TO}\,(m/S)}{s_\text{TOFL}\,\sigma\,C_{L\max,TO}}\;(k_\text{TO} = 2.34\ \text{m}^3/\text{kg}).
$$

Here $\sigma$ is the density ratio and $m_\text{ML}/m_\text{MTO}$ the landing-to-takeoff mass ratio (your constraint's `beta`).

## Reading an overlay

On the lightweight fighter (one project, three methods; see the short example
[Compare constraint methods](../examples/short/compare-methods.md)) the formulations disagree
most where you would expect: takeoff and landing. Mattingly integrates the ground roll with the
actual thrust lapse and gives the tighter takeoff line, so the design is takeoff-limited at 71.3 psf; Torenbeek and Loftin
relax takeoff (their formulations are for transports) and the design moves to 59.4 and 57.3 psf, now limited by the 500 ft/s specific excess power requirement. When methods disagree, the usual culprits are:
different $\beta$, a different assumed $C_{L\max}$ in takeoff, a different liftoff speed factor, or lapse models with
different throttle-ratio assumptions. The disagreement is a **measure of model uncertainty**, which is the reason for overlaying.

## What the other books contribute

**Nicolai and Carichner**, *Fundamentals of Aircraft and Airship Design* ({cite:t}`nicolai2010`). The same master-equation
structure with an energy-maneuverability emphasis for fighters: $P_s$ plots, turn-rate constraints (Chapter 3, Sections 3.7 to 3.10),
wing loading from range, loiter, landing and takeoff, combat and high-altitude cruise (Chapter 6), takeoff and landing with ground effect
(Chapter 10), a detailed high-lift treatment (Chapter 9). ACD covers the forms of Chapters 3 and 6 through the master equation.

**Raymer**, *Aircraft Design: A Conceptual Approach* ({cite:t}`raymer2018`). Chapter 5 gives statistical thrust-to-weight by aircraft type
and a parametrised constraint set for wing loading (Sections 5.2 to 5.4); Chapter 3 the empty-weight fractions that ACD does implement as a [weight model](weights.md);
Chapter 17 performance. Use it for statistical sanity checks of a design point.

**Roskam**, *Airplane Design* Parts I and VII ({cite:t}`roskam1`, {cite:t}`roskam7`). Part I preliminary sizing (its empty-weight regression is implemented as a [weight model](weights.md));
Part VII the FAR and military requirements that the requirement presets draw on.

## Which should I use?

Start with Mattingly (the default). Overlay Torenbeek and Loftin when the aircraft is a jet and field length matters, and treat the
spread between them as the uncertainty on your wing loading. Use the statistical weight models as a
cross-check of the weight closure, not as a replacement of a calibrated model for your aircraft.
