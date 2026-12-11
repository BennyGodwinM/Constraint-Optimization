# Sizing: weight closure and the design point

The constraints say how much thrust or power a given wing loading needs. Sizing turns that into
an aircraft weight and finds the best wing loading.

## The weight closure

Takeoff weight is the sum of payload, fuel and empty weight, and fuel, wing and engine weights all
scale with it, so $W_0$ appears on both sides. The model is

:::{math}
:label: eq-closure
W_0 = \frac{W_\text{payload}}{1 - f_\text{fuel}\!\left(\dfrac{W}{S}\right) - f_\text{fixed} - \dfrac{c_w\,g}{W/S} - \dfrac{T/W}{(T/W)_\text{eng}}}
:::

| Term | Meaning | Input |
|---|---|---|
| $W_\text{payload}$ | Crew and payload carried the whole mission | `payload` |
| $f_\text{fuel}(W/S)$ | Mission fuel fraction, which depends on wing loading through $L/D$ ([Mission](mission.md)) | `[[mission]]`, `fuel_reserve_factor` |
| $f_\text{fixed}$ | Everything else that scales with $W_0$: fuselage, tail, gear, systems | `fixed_fraction` |
| $c_w\,g/(W/S)$ | Wing structure: $c_w$ is mass per unit wing area, so the fraction is $c_w S g/W_0$ | `wing_mass_per_area` |
| $(T/W)/(T/W)_\text{eng}$ | Engine weight fraction: installed thrust loading over engine thrust-to-weight | `engine_specific` |

Because the closed form depends on $(W/S,\ T/W)$ only, no iteration is needed, and the surface
over that plane is cheap to compute in parallel. Components:

$$W_\text{fuel} = f_\text{fuel}W_0,\quad W_\text{wing} = \frac{c_w\,g}{W/S}W_0,\quad
W_\text{eng} = \frac{T/W}{(T/W)_\text{eng}}W_0,\quad W_\text{fixed} = f_\text{fixed}W_0,$$

and $W_E = W_\text{wing} + W_\text{eng} + W_\text{fixed}$. The wing area is $S = W_0 g/(W/S)$.
When the denominator is below 0.02 the closure is declared **infeasible**: no aircraft exists
with those fractions. In `acd-mdo` this is the `weight closure` constraint.

:::{warning}
The weight model is a placeholder: transparent, differentiable, and calibratable, but not
predictive for configurations you have no reference for. Replace it with component weight
methods ({cite:t}`raymer2018`, Chapter 15; {cite:t}`roskam1`, Part V) as they are added. See
[Calibration](../workflow/calibration.md).
:::

## The weight surface

For every pair $(W/S,\ T/W)$ in the sweep, the closure gives the objective (takeoff weight by
default). The **feasible region** is where $T/W$ is at least the envelope value. The surface is
what the 3D tab draws.

:::{figure} /_static/figures/surface-fighter.png
:alt: 3D surface of takeoff weight over wing loading and thrust loading for the fighter
:name: fig-surface-fighter

Takeoff weight over the design space for the fighter. Along the green envelope, the weight
is smallest: adding more thrust than the constraints require only adds engine weight. The yellow dot
is the minimum.
:::

## The design-point search

Because extra thrust always adds weight, the minimum lies **on the envelope**, so the problem is
one-dimensional. The solver:

1. evaluates the envelope and the objective on the `n_ws` grid points in parallel
   (Rayon, all cores);
2. picks the best grid point;
3. refines it with a golden-section search between its neighbours (80 iterations);
4. keeps the grid point if refinement did worse (it never should; the check guards against a
   non-unimodal objective);
5. reports the *active* constraints as every constraint within 0.5 % of the requirement.

The optimizer in `acd-mdo` solves the same problem as a smooth nonlinear program, with the same
physics, so the two agree to $10^{-6}$ ("vs Rust" in the output).

:::{figure} /_static/figures/theory-envelope-objective.png
:alt: Takeoff weight along the constraint envelope against wing loading
:name: fig-envelope-objective

The one-dimensional objective along the envelope for the fighter. The minimum is where the
steeply rising takeoff thrust requirement meets the falling wing-weight benefit.
:::

## Objectives

| Objective | Meaning | Where available |
|---|---|---|
| `takeoff_weight` | $W_0$ | Rust engine, app, `acd-mdo` |
| `empty_weight` | $W_E$ | Rust engine, app, `acd-mdo` |
| `fuel_weight` | $W_\text{fuel}$ | Rust engine, app, `acd-mdo` |
| `wing_area` | $S$ | `acd-mdo` |
| `installed` | $T_\text{SL}$ or $P_\text{SL}$ | `acd-mdo` |
| weighted blends | $\sum w_k f_k/f_k^\text{ref}$ | `acd-mdo` |

Different objectives give different design points. Minimizing wing area (a small carrier-deck
footprint) pushes to higher wing loading and higher thrust; minimizing fuel pushes toward the
best-$L/D$ wing loading.

```{literalinclude} /_generated/short/wing-area.txt
:language: text
:caption: Fighter minimizing wing area instead of takeoff weight (acd-mdo --set objective=wing_area).
```
