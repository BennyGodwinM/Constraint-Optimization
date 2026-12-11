# Long-endurance UAV

**Project file:** `examples\male_uav.toml`

A medium-altitude long-endurance (MALE) reconnaissance UAV with a turbocharged piston engine and
pusher propeller. Endurance sizes the aircraft, and the example shows what happens when a requirement is
**too ambitious for the technology**: the weight closure fails.

## Requirements

| Requirement | Value |
|---|---|
| Payload (EO/IR turret, radar, SATCOM) | 250 kg |
| Mission | 500 nmi transit at 150 kt, **24 h** on station, 500 nmi return |
| Takeoff ground roll | 2,000 ft |
| Landing ground roll | 2,000 ft (65 % weight) |
| Stall speed | 65 kt |
| Cruise | 150 kt at 20,000 ft |
| Climb | 500 ft/min at 25,000 ft, 110 kt (95 % weight) |
| Orbit | 30° bank (n = 1.155) at 110 kt, 20,000 ft |

## The project file

```{literalinclude} ../../../examples/male_uav.toml
:language: toml
:caption: examples/male_uav.toml
```

Notes:

* **`k1 = 0.022`** is a high-aspect-ratio wing (aspect ratio about 18, $e \approx 0.8$) and `cd0 = 0.025`.
  The loiter $L/D_\text{max} = 0.5/\sqrt{0.025 \times 0.022} = 21.3$.
* **`sfc`** is the equivalent TSFC at the mission speed, 0.25 1/h in transit and 0.20 1/h on station
  (a lower speed lowers $c = c_p V/\eta$); see [Mission and fuel](../../theory/mission.md).
* **`wing_mass_per_area = 14`** kg/m² reflects a light composite wing.
* **`engine_specific = 110`** W/N is about 1.1 kW/kg installed, a turbocharged piston plus its cooling and propeller.

## Result

```{literalinclude} /_generated/male_uav/run.txt
:language: text
```

:::{figure} /_static/figures/diagram-male_uav.png
:alt: Constraint diagram of the UAV
:name: fig-ex-uav-diagram

The UAV's diagram, with power loading P/W in W/N. The design point is held at the left by the 65 kt stall limit.
:::

Takeoff weight is 7,712 lb at only **20 psf** wing loading, with P/W = 16.2 W/N. The wing loading is set by the
stall limit, and the climb at 25,000 ft sets the power: the thin air makes the climb requirement the one
that drives the engine.

## Buildup

:::{figure} /_static/figures/buildup-male_uav.png
:alt: Weight buildup of the UAV
:name: fig-ex-uav-buildup

Payload is only 7 % of takeoff weight; fuel is 32 %.
:::

The mission fuel fraction is 31.8 %: the 24 h on-station loiter alone burns about 19 % of the takeoff weight
(segment fraction 0.798), and the two transit legs about 5 % and 6 % of the weight at the start of each leg. A payload of 551 lb takes a 7,712 lb aircraft: this is
what makes long-endurance aircraft expensive.

## Optimizer analysis

```{literalinclude} /_generated/male_uav/mdo.txt
:language: text
```

* **Active**: the 500 ft/min climb at 25,000 ft (λ = 7,228) and the 65 kt stall (λ = 10,176).
* Multistart: 6 of 8 starts ended at a feasible optimum and all of those agree. The other two did not
  converge to a feasible point, which is easy to happen when the fuel fraction leaves so little margin.
* **Sensitivities** are larger than in the other examples. The fixed *mission* fractions (takeoff and climb, landing) have elasticities of −11.1 and
  −10.2, `fixed_fraction` +4.5 and `fuel_reserve_factor` +4.4: for this aircraft, a 1 % change in
  a mission fixed fraction changes the takeoff weight by about **10 %**.

:::{figure} /_static/figures/sensitivities-male_uav.png
:alt: Elasticities for the UAV
:name: fig-ex-uav-sens

For the UAV, small changes in empty-weight fraction have a magnified effect on weight.
:::

That amplification is the rule for endurance-dominated aircraft. The takeoff weight is
$W_0 = W_\text{payload}/(1 - f_\text{fuel} - f_\text{fixed} - \ldots)$, and the denominator is small
(here about 0.32), so a small absolute change in any fraction is a large relative change.

## Trade studies: the cliff

### Endurance

:::{figure} /_static/figures/parametric-male_uav-0.png
:alt: Optimum weight against on-station endurance
:name: fig-ex-uav-endurance

Optimum takeoff weight against on-station endurance. The points for 30 h and 36 h do not exist: the weight closure fails.
:::

| Endurance | Optimum takeoff weight |
|---|---|
| 12 h | 3,381 lb |
| 18 h | 4,753 lb |
| 24 h | 7,712 lb |
| 30 h | **no feasible design** |
| 36 h | **no feasible design** |

The weight grows steeply and then there is no solution: at 30 h, the fuel fraction plus the
other fractions exceed one, and `acd-mdo` reports the *weight closure* constraint as active and infeasible. This is the
Breguet equation at work: endurance enters as $\exp(-Ec/(L/D))$, so each extra hour burns
a fixed *fraction* of a weight that is already larger. The only escapes are a better $L/D$, a lower fuel
consumption, a lighter airframe, or less payload.

### Aspect ratio (induced drag)

:::{figure} /_static/figures/parametric-male_uav-1.png
:alt: Optimum weight against K1
:name: fig-ex-uav-k1

Optimum takeoff weight against the induced-drag factor $K_1$ (a proxy for aspect ratio).
:::

Going from $K_1$ = 0.018 to 0.027 (a less slender wing) takes the aircraft from 5,679 lb to 13,088 lb, and at
0.030 it does not close. Since $K_1 = 1/(\pi A e)$, this says
**aspect ratio is worth more than almost anything else** for this mission, and it is the strongest argument for the
[geometry design variables](../../theory/optimization.md): in this project $K_1$ is an input and the wing is not charged
for the weight of a longer span (the `wing_mass_per_area` stays 14 kg/m² regardless).

:::{warning}
Because the wing weight does not grow with aspect ratio in this model, the aspect-ratio study
overstates the benefit of a slender wing. The study is a good illustration of the method and a poor
design guide until a span-dependent wing weight is in the model.
:::

## Try next

1. Reduce the endurance to 20 h and find how much payload could be carried (change `masses.payload` and
   look at the weight).
2. Lower the on-station `sfc` from 0.20 to 0.16 and see how much weight (or endurance) it buys.
3. Raise `fuel_reserve_factor` from 1.05 to 1.10, and compare with the sensitivity of 4.4: the linear estimate
   fails for such a large change; the full re-solve tells you.
