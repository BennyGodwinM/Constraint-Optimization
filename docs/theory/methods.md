# Methods and perspectives

Constraint analysis was developed in several textbooks with slightly different equations,
assumptions and empirical data. Designers cross-check the methods, so ACD is built to **overlay
them on one diagram**. This page says what each book contributes, what ACD implements today and
what is planned. Chapter and equation numbers are from the editions listed in the
[bibliography](../bibliography.md).

:::{admonition} Planned
:class: planned
Method selection and overlay (one curve family per method on the same axes, toggled per
method) is {bdg-warning}`planned`. Today the diagram uses the Mattingly/Nicolai master-equation
formulation throughout.
:::

## Mattingly, Heiser and Pratt: *Aircraft Engine Design* {bdg-success}`implemented`

The master equation {eq}`eq-master`, the Case 6 takeoff roll, the landing and stall limits and the
jet lapse models ({cite:t}`mattingly2002`, Chapter 2). Its design emphasis is the *engine*
matched to the *aircraft*, so the thrust-lapse and throttle-ratio models are the most careful of
the four books. ACD's jet lapse models and takeoff roll were checked against it equation by
equation; see [Verification](verification.md).

## Nicolai and Carichner: *Fundamentals of Aircraft and Airship Design* {bdg-info}`partial`

The same master-equation structure, with an energy-maneuverability emphasis for fighters: specific
excess power $P_s$ plots, turn-rate constraints and the energy-state approximation
({cite:t}`nicolai2010`, Chapter 3, Sections 3.7 to 3.10), wing loading from range, loiter, landing
and takeoff, combat and high-altitude cruise (Chapter 6), takeoff and landing analysis with
ground effect (Chapter 10), and a detailed high-lift treatment (Chapter 9). ACD covers the
constraint forms of Chapter 3 and 6 through the master equation. Planned: the ground-effect
corrections of Chapter 10, the powered-lift STOL models of Chapter 9, and the *HALE*
(high-altitude long-endurance) wing-loading methods of Sections 6.6 and 6.7.

## Raymer: *Aircraft Design: A Conceptual Approach* {bdg-warning}`planned`

Raymer's Chapter 5 gives statistical thrust-to-weight ratios by aircraft type
($T/W = aM_\text{max}^C$) and a parametrised constraint set for wing loading (stall,
takeoff, landing, cruise, instantaneous and sustained turn, climb), in Sections 5.2 and 5.3, with
the selection of $T/W$ and $W/S$ in 5.4. Chapter 6 treats rubber and fixed-engine sizing, and
Chapter 15 the statistical component weights that will replace ACD's placeholder weight model.
Chapter 17 gives performance and flight mechanics. {cite:t}`raymer2018` is the source for
statistical sanity checks of any design point: the app will overlay the book's typical $T/W$
band for the aircraft class.

## Torenbeek: *Advanced Aircraft Design* {bdg-warning}`planned`

Scope is subsonic civil transports, so it complements the military-first plan: constraints
expressed as minimum installed thrust and wing size from cruise with initial-altitude
capability, OEI climb gradients, engine-out altitude capability, takeoff field length (TOFL) and
approach speed or landing field length ({cite:t}`torenbeek2013`, Chapter 9). Key differences from
the textbooks above: TOFL is the longest of 1.15 times the all-engine distance, the continued
takeoff with one engine out and the accelerate-stop distance (Section 9.4.1), and the principal
variable for a TOFL constraint is **span loading** $W/b^2$ rather than wing loading. The app will
therefore let a constraint be drawn against span loading as an alternative horizontal axis.

## Roskam: *Airplane Design* (Parts I and VII) {bdg-warning}`planned`

{cite:t}`roskam1` (preliminary sizing from regression of weights, matched to the mission) and
{cite:t}`roskam7` (FAR and military requirements for performance and flying qualities) form
the basis of the requirement libraries and the component weights: Part VII for the military and
FAR requirement sets, and Part V for component weights.

## Which should I use?

Until overlays arrive: use ACD's constraint set as the structural check, and cross-check the
design point against the other books' statistical charts by hand. If you find a disagreement,
the usual culprits are: different $\beta$, different assumed $C_{L\max}$ in takeoff, a different
takeoff speed factor, or lapse models with different throttle-ratio assumptions.
