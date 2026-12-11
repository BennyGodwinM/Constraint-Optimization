# Weight models

The sizing closure ([Sizing](sizing.md)) needs an **empty weight** for every candidate design. The project's
`[weight_model]` table selects how it is computed. The default keeps the parametric placeholder
used throughout the examples; two statistical models from the textbooks replace it when you want
numbers that follow published aircraft.

| `kind` | What it does | Source |
|---|---|---|
| `simple` (default) | Fixed fraction plus wing mass per area plus engine mass from installed thrust: the closure of [Sizing](sizing.md) | placeholder |
| `raymer` | Empty-weight fraction $W_e/W_0 = A\,W_0^{C}\,K_{vs}$ for a chosen aircraft class | {cite:t}`raymer2018`, Table 3.1 |
| `roskam` | $\log_{10}W_E = (\log_{10}W_{TO} - A)/B$ for a chosen class | {cite:t}`roskam1`, Section 2.5, Eq. 2.16 and Table 2.15 |
| `raymer_custom`, `roskam_custom` | The same forms with your own constants | your data |

## Raymer

The fraction is a regression on takeoff weight. $A$ and $C$ come from the class (for example
`jet_fighter`), with $W_0$ in kilograms in the metric column of the table; $K_{vs}$ is 1.04 for a
variable-sweep wing and 1.00 otherwise. Composite structure is taken as 0.95 times the
statistical value, the book's rule of thumb. ACD implements the 16 classes of Table 3.1.

## Roskam

Weights are in pounds in the regression. ACD implements the rows of Table 2.15 whose text could be
read reliably. Several rows (homebuilt, single-engine piston, agricultural, and the military
patrol, bomber and transport rows) are not available; choose `roskam_custom` with your own
$A$ and $B$ for those.

## Tying the regression to the design point

A statistical regression depends only on $W_0$, not on wing loading or thrust loading, so by itself it
would make the weight surface flat in $W/S$ and $T/W$ and the minimum meaningless. Two optional
adjustments reintroduce the dependence. Each adds only the *difference* from a reference design that is already inside the regression:

* `reference_loading`: the $T/W$ (or $P/W$) the regression already contains. Empty weight changes by $W_0\,(\text{loading}-\text{reference})/\text{engine\_specific}$.
* `reference_wing_loading` (N/m²): the wing loading already contained. Empty weight changes by $W_0\,\big(c_w g/(W/S) - c_w g/(W/S)_{ref}\big)$, with $c_w$ the `wing_mass_per_area`.

Leave both out to use the pure regression.

```toml
[weight_model]
kind = "raymer"
class = "jet_fighter"
reference_loading = 0.9
reference_wing_loading = 3500.0
```

:::{admonition} Statistical models do not agree with each other
:class: warning
For the lightweight fighter (payload 1,800 kg) the simple model gives 9,760 lb, the Roskam class
regression 11,166 lb and the Raymer jet-fighter regression 21,112 lb. Regressions describe
*typical* aircraft of the class; a 1,800 kg payload is a small fraction of the takeoff weight of
the aircraft in the book's data. Use the statistical models when your payload and mission resemble
the class, and treat a large spread as information about how far outside the data you are. See the short
example [Compare weight models and layouts](../examples/short/layouts-and-weights.md).
:::

Selecting a model in the app: **Weight model** in the sidebar (with a class picker for Raymer and
Roskam) or the **weights** section of the Editor.
