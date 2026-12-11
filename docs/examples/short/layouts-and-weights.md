# Compare weight models and layouts

**Question.** What does a canard, a flying wing or a different empty-weight model do to the fighter?

The bundled files `examples/layout_*.toml` and `examples/weights_*.toml` change one thing each. Running them:

| Project | Change | Takeoff weight | W/S | T/W |
|---|---|---|---|---|
| `fighter.toml` | baseline | 9,760 lb | 71.3 psf | 0.883 |
| `layout_canard.toml` | `layout = "canard"` | 9,800 lb | 69.9 psf | 0.897 |
| `layout_tandem.toml` | `layout = "tandem_wing"` | 9,766 lb | 71.9 psf | 0.909 |
| `layout_twin_boom.toml` | `layout = "twin_boom"` | 10,091 lb | 72.0 psf | 0.894 |
| `layout_flying_wing.toml` | `layout = "flying_wing"` | 8,504 lb | 53.1 psf | 0.833 |
| `weights_roskam.toml` | Roskam class regression | 11,166 lb | 71.3 psf | 0.883 |
| `weights_raymer.toml` | Raymer jet-fighter regression | 21,112 lb | 71.3 psf | 0.883 |

```{literalinclude} /_generated/short/layout_flying_wing.txt
:language: text
```

**Reading it.** The first four rows move the design a few percent: a canard or twin boom costs a little
weight, a tandem wing about nothing. The flying wing is 13 % lighter at a much lower wing loading (53 psf): the layout removes the tail mass and the drag
and $C_{L\max}$ multipliers it applies move the design point. **These layout coefficients are mostly placeholders** (see
[Layouts and lift systems](../../theory/layouts.md)): use them for direction, and replace them with your own data in
the `[layout]` table.

The weight models do **not** change the wing loading or thrust loading here (the statistical
regressions do not depend on them), only the weight. The 11,166 versus 21,112 lb spread is a warning about
extrapolating a statistical regression to a payload that is small for the class; see
[Weight models](../../theory/weights.md).

```toml
# weights_roskam.toml
[weight_model]
kind = "roskam"
class = "fighter_jet_external_load"
reference_loading = 0.9
reference_wing_loading = 3500.0
```
