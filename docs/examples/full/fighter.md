# Lightweight fighter

**Project file:** `examples\fighter.toml`

## Requirements

A lightweight multirole fighter with an afterburning low-bypass turbofan:

| Requirement | Value |
|---|---|
| Payload (crew, weapons, avionics) | 1,800 kg |
| Takeoff ground roll, sea level | 1,500 ft |
| Landing ground roll | 2,500 ft |
| Stall speed | 110 kt |
| Dash | Mach 1.2 at 30,000 ft (85 % weight) |
| Sustained turn | 4 g at Mach 0.9, 15,000 ft |
| Specific excess power | 500 ft/s at Mach 0.9, 15,000 ft |
| Service ceiling | 50,000 ft |
| Mission | 250 nmi out and back at Mach 0.85, 35,000 ft, 20 min loiter |

## The project file

```{literalinclude} ../../../examples/fighter.toml
:language: toml
:caption: examples/fighter.toml
```

Notes on the choices:

* **`low_bypass_max`** with `throttle_ratio = 1.0`: an afterburning engine at maximum power. The dash and
  turn constraints use this power setting (military power is `low_bypass_dry`).
* **`cdr = 0.004`** on the dash and turn constraints is the drag of external stores and pylons.
  Setting it per constraint lets a clean-aircraft cruise and a loaded combat turn coexist.
* **`beta`** values reflect fuel states: 0.85 at combat weight (after cruise out), 0.7 at the ceiling
  (near the end of the mission), 0.7 and 0.8 for landing and a clean stall.
* **The mission** has fixed fractions for takeoff and climb, a cruise and a loiter at the best-endurance
  $L/D$, and the return.

## Result

```console
$ acd run examples\fighter.toml
```

```{literalinclude} /_generated/fighter/run.txt
:language: text
```

:::{figure} /_static/figures/diagram-fighter.png
:alt: Constraint diagram of the fighter
:name: fig-ex-fighter-diagram

The fighter's constraint diagram. Curves above the green envelope are inactive; the dashed vertical
lines are the stall (3,923 N/m², about 82 psf) and landing ceilings.
:::

**What the diagram says.**

* The **takeoff** line rises with wing loading and meets the envelope at the design point: it is the active
  constraint there. T/W = 0.883.
* To the left, the **Ps 500 ft/s** curve dominates; it is nearly flat in W/S, because at M 0.9
  the induced drag is small and the requirement is mostly parasite drag and excess power.
* The Mach 1.2 dash and the 4 g turn are inside the envelope; the turn needs 0.456 at the design
  point, 48 % margin.
* The **stall limit** at 81.9 psf (110 kt, clean CLmax 1.6) is the right-hand end of the sweep.

## Buildup

:::{figure} /_static/figures/buildup-fighter.png
:alt: Weight buildup of the fighter
:name: fig-ex-fighter-buildup

Takeoff weight of 9,760 lb: payload 3,968 lb (41 %), fuel 1,669 lb (17 %), empty weight 4,122 lb.
:::

The mission fuel fraction is 17.1 %: cruise out 4.8 % ($L/D$ = 9.4), loiter 2.6 % ($L/D_{max}$ = 10.2),
cruise back 4.9 %, and the fixed segments. The 9.4 cruise $L/D$ is modest: it is a supersonic-capable
wing flown at M 0.85 with a clean polar of $C_{D0}$ = 0.020 and $K_1$ = 0.12.

## The 3D surface

:::{figure} /_static/figures/surface-fighter.png
:alt: 3D weight surface of the fighter
:name: fig-ex-fighter-surface

Takeoff weight over wing loading and thrust loading. The green envelope is the valley floor.
:::

## What the optimizer adds

```console
$ acd-mdo run examples\fighter.toml --out out
```

```{literalinclude} /_generated/fighter/mdo.txt
:language: text
```

* **Active set**: only the takeoff run (λ = 1,204). The next-closest constraint is the Ps
  requirement, with a margin of only 12 %; the stall limit has a margin of 15 %.
* **Sensitivities**: the three fixed mission fractions dominate (elasticities about −2.3: a 1 % better
  fixed fraction saves 2.3 % of takeoff weight); then payload (+1.0), the engine throttle ratio (−0.96),
  and the takeoff constraint's weight fraction and lift-off speed factor (both +0.59).

:::{figure} /_static/figures/sensitivities-fighter.png
:alt: Elasticities for the fighter
:name: fig-ex-fighter-sens

What drives the fighter's takeoff weight.
:::

The model says **negotiating the takeoff distance and the lift-off speed factor** is worth more than most
aerodynamic details: each 1 % in `liftoff_speed_factor` (1.2 to 1.212) is 0.59 % of weight.

## Trade studies

* Relax the takeoff to 2,500 ft and the Ps constraint takes over: weight falls 7 %
  ([recipe](../short/change-a-requirement.md)).
* Raise CLmax (takeoff) to 2.6 and it falls 6.4 % ([recipe](../short/high-lift.md)).
* A 10 % lower throttle ratio costs 17 % weight ([recipe](../short/engine-lapse.md)).
* Engine size can come down 8.5 % for 0.3 % weight ([recipe](../short/tradeoff-curve.md)).

## Try next

1. Add a second mission segment, a 100 nmi low-altitude dash at Mach 0.9, and see how the fuel fraction grows.
2. Change `kind` to `low_bypass_dry` (no afterburner) and look at which constraints become impossible.
3. Calibrate `fixed_fraction` to a real light fighter ([Calibration](../../workflow/calibration.md)).
