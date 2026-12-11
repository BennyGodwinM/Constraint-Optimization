# Tactical airlifter

**Project file:** `examples\tactical_airlifter.toml`

A medium four-engine airlifter that must operate from short, semi-prepared fields. Field performance
drives the design, and the example shows how a **high-lift wing** and **reachability limits** shape the
diagram.

## Requirements

| Requirement | Value |
|---|---|
| Payload (cargo, loadmaster, crew) | 20,000 kg (44,092 lb) |
| Takeoff ground roll, semi-prepared field ($\mu$ = 0.05) | 4,500 ft |
| Landing ground roll (80 % weight, 0.35 g braking) | 2,500 ft |
| Cruise | Mach 0.72 at 30,000 ft (95 % weight) |
| Initial climb | 2,500 ft/min at 180 kt, sea level (+ 0.010 drag for gear and flaps) |
| Ceiling | 35,000 ft, 300 ft/min at Mach 0.70 (90 % weight) |
| Turn | 2 g at 250 kt, 10,000 ft |
| Mission | 1,500 nmi cruise at Mach 0.72, 30 min hold |

## The project file

```{literalinclude} ../../../examples/tactical_airlifter.toml
:language: toml
:caption: examples/tactical_airlifter.toml
```

Notes:

* `cl_max_takeoff = 2.6` and `cl_max_landing = 3.0` reflect a powerful high-lift system (slotted flaps
  with blowing or large Fowler flaps). These are the most influential inputs for field performance.
* `k1 = 0.042` corresponds to aspect ratio about 8 with a span efficiency near 0.95.
* The `[mdo]` table asks for 8 multistarts, a Pareto front and a takeoff-distance study.

## Result

```{literalinclude} /_generated/tactical_airlifter/run.txt
:language: text
```

:::{figure} /_static/figures/diagram-tactical_airlifter.png
:alt: Constraint diagram of the airlifter
:name: fig-ex-air-diagram

The airlifter's constraint diagram. The takeoff constraint rises with wing loading; the 2 g turn stops at
130 psf where it needs more than CLmax.
:::

The takeoff weight is 124,196 lb at W/S = 130 psf, T/W = 0.397, wing area 954 ft². The takeoff line is
active, and the design is also **at the end of the feasible range** for the turn: at 130 psf, the 2 g turn
at 250 kt needs a lift coefficient equal to `cl_max_clean` = 1.5, and beyond it the condition is
unreachable.

## Buildup

:::{figure} /_static/figures/buildup-tactical_airlifter.png
:alt: Buildup of the airlifter
:name: fig-ex-air-buildup

Payload 44,092 lb, fuel 23,132 lb (18.6 %), wing 10,744 lb, engines 8,969 lb, other 37,259 lb.
:::

Payload is 35.5 % of takeoff weight, fuel 18.6 %. The mission: cruise 12.5 % burnt (L/D = 15.9), hold 1.5 %,
plus the fixed fractions.

## The 3D surface

:::{figure} /_static/figures/surface-tactical_airlifter.png
:alt: Takeoff weight surface of the airlifter
:name: fig-ex-air-surface

Weight surface of the airlifter.
:::

## Optimizer analysis

```{literalinclude} /_generated/tactical_airlifter/mdo.txt
:language: text
```

Two active constraints: the **takeoff run** (λ = 11,431) and the **lift-coefficient limit of the 2 g turn**
(λ = 8,630). The turn limit acts like a wing-loading ceiling: the optimizer would like a higher wing loading
(smaller wing, lighter) but the turn needs lift. To go further, the options are higher clean CLmax (slats),
or a lower turn requirement, and the multiplier says how much each would be worth.

:::{figure} /_static/figures/sensitivities-tactical_airlifter.png
:alt: Elasticities for the airlifter
:name: fig-ex-air-sens

What drives the airlifter's takeoff weight.
:::

Reading the sensitivities: the three fixed fractions again top the list (−2.6, −2.6, −2.5), payload is exactly 1,
`fixed_fraction` is 0.85 (airframe empty weight matters a lot), the reserve factor 0.52, and the
takeoff-weight fraction β and lift-off factor (0.38, 0.33) show the field performance coupling.
The cruise range and `sfc` have equal elasticity of 0.34: because they enter as a product in the Breguet
exponent, a 1 % better engine efficiency is worth exactly as much as a 1 % shorter range.

## Trade studies

### Takeoff distance

:::{figure} /_static/figures/parametric-tactical_airlifter-0.png
:alt: Takeoff weight and T/W against the takeoff distance
:name: fig-ex-air-param

Parametric study of the takeoff distance requirement.
:::

| Takeoff distance | Optimum takeoff weight |
|---|---|
| 3,000 ft | 138,545 lb |
| 3,500 ft | 131,636 lb |
| 4,000 ft | 127,239 lb |
| 4,500 ft | 124,194 lb |
| 5,500 ft | 120,258 lb |
| 6,500 ft | 119,403 lb |

Diminishing returns: going from 3,000 ft to 4,500 ft saves 10 %, but from 4,500 to 6,500 ft only 4 %, because
at long distances the turn and ceiling take over as the active constraints
(`mdo_parametric.csv` lists the active set at each row).

### Weight against thrust

:::{figure} /_static/figures/pareto-tactical_airlifter.png
:alt: Pareto front for the airlifter
:name: fig-ex-air-pareto

Takeoff weight against installed thrust for the airlifter.
:::

Across the Pareto front, from 219 kN (minimum weight) to 192 kN, takeoff weight rises from 124,196 lb to
131,146 lb: 12.5 % less installed thrust costs 5.6 % in weight. An airlifter with fewer, smaller engines is
possible but pays for it in both takeoff weight and wing loading (the front moves to a lower wing loading as the
thrust falls).

## Try next

1. Reduce `cl_max_takeoff` to 2.2 and see how much heavier the aircraft is, then check
   the elasticities to decide whether the blown-flap system pays for itself.
2. Change the engine to `kind = "propeller"` with a turboprop (add `eta` and use `engine_specific = 450`) and
   compare the weight, mission fuel, and the active constraints.
3. Put a heavier payload (30,000 kg) and see where the weight closure starts to fail.
