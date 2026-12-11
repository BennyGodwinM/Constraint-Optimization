# Core concepts

A short vocabulary. Each term links to the theory page that develops it.

**Wing loading, W/S.** Takeoff weight divided by wing area. Large W/S means a small wing: low
drag and a smooth ride, but high stall speed and long takeoff and landing runs. Units: N/m² or
lbf/ft² (psf). Everything in the diagram is plotted against it.

**Thrust loading, T/W.** Sea-level static installed thrust divided by takeoff weight. For
propeller aircraft the app uses **power loading**, P/W, in W per N of takeoff weight. The vertical
axis of the diagram.

**Constraint.** A performance requirement the aircraft must meet, written as a minimum thrust
loading at each wing loading (cruise, turn, climb, takeoff...) or as a maximum wing loading (stall,
landing). See [Constraints](../theory/constraints.md).

**Master equation.** The one equation, shared by all thrust-type constraints, that relates thrust
loading to wing loading, weight fraction, lapse, drag and the flight condition. See
[The master equation](../theory/master-equation.md).

**Lapse, α.** How installed thrust (or power) at altitude and speed compares with sea-level
static. See [Propulsion lapse](../theory/propulsion.md).

**Weight fraction, β.** The aircraft weight at a constraint's flight condition as a fraction of
takeoff weight. A constraint flown with half the fuel gone has β of about 0.8.

**Envelope.** At each wing loading, the highest thrust loading any constraint asks for. Above the
envelope every constraint is met. The green line in the app.

**Design point.** The point on the envelope (or inside the feasible region) the sizing selects: the
minimum of the chosen objective. See [Sizing](../theory/sizing.md).

**Weight closure.** Takeoff weight appears on both sides of the sizing equation (fuel and engine
weight scale with it), so it is solved for. The closure fails (no aircraft exists) when the
fractions add up to nearly one or more.

**Active constraint.** A constraint that is exactly met at the optimum. Relaxing it lowers the
objective; the **Lagrange multiplier** tells you by how much. See
[Optimization](../theory/optimization.md).

**Fidelity tier.** ACD is built in tiers. The current tier uses closed-form constraint analysis
and parametric weights. Higher tiers will replace the parametric weights with component methods
and call external tools (ASWING, DUST, MBDyn, MYSTRAN, CalculiX) for loads, aeroelasticity and
structures. See [External tools](../external-tools/index.md).

:::{admonition} What a constraint diagram can and cannot tell you
:class: important
A constraint diagram answers "how big must the engine and wing be to meet these requirements?"
It does not design the aircraft. It ignores geometry (aspect ratio is folded into K1, sweep into
CLmax), stability and control, structural sizing beyond a per-area wing mass, and cost. Treat the
output as the starting point for configuration layout, and as a fast way to see which requirement
is driving the design.
:::
