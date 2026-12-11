# Presets: editing and creating your own

A **preset** is simply a project file: a TOML text file holding a complete set of inputs. The
bundled presets are the four files in the `examples` folder, and anything you save beside them is a
preset too. Presets are the fastest way to learn the tool: load one, change a number, and watch the design
move.

| Preset | Class | Use it as a starting point for |
|---|---|---|
| `fighter.toml` | Lightweight fighter, afterburning turbofan | Supersonic military jets; energy-maneuverability constraints |
| `turboprop_trainer.toml` | Two-seat turboprop trainer | Propeller aircraft sized on power loading |
| `tactical_airlifter.toml` | Four-engine high-bypass airlifter | Transports with demanding field performance |
| `male_uav.toml` | Piston-powered long-endurance UAV | Endurance-driven aircraft; piston and propeller; low wing loading |

## Edit a preset (today)

1. **Copy it.** Never edit the bundled file: copy it to your own folder.

   ```console
   $ copy examples\fighter.toml mine\my-fighter.toml
   ```

   or print the bundled fighter with `acd example > my-fighter.toml`.
2. **Open it in a text editor** (Notepad, VS Code). Every number has a comment explaining it; every
   input is in the [Parameter glossary](../reference/parameters.md).
3. **Check it.** `acd check my-fighter.toml` catches syntax errors and bad unit strings in
   milliseconds.
4. **Run it**: `acd run my-fighter.toml`, or load it in the app (*Open…* or paste its path and press *Load*).
5. **Iterate.** In the app, move the sliders and watch; in the file, edit and re-run. When you like
   the result, *Export report* writes `project.toml` with the slider values as they were (see
   [the tour](../getting-started/tour.md)), which is how you save a preset from the app today.

:::{warning}
The app's sliders clamp to fixed ranges today; a value outside a slider's range is changed when the panel
is drawn. Edit unusual values in the file and run them with `acd`, or check the slider values after
loading (see [the tour](../getting-started/tour.md)).
:::

## Create a new preset from scratch

Start from the nearest bundled preset rather than a blank file, because the structure (a drag polar, an
engine, weights, mission, constraints, sweep) is the same for every aircraft. Then:

1. Replace the **requirements**: the `[[constraints]]` tables ([From requirements to constraints](from-requirements.md)).
2. Replace the **mission**: the `[[mission]]` tables.
3. Set the **aerodynamics** and **propulsion** for your configuration ([Choosing the model inputs](choosing-inputs.md)).
4. **Calibrate the weights** against a similar aircraft ([Calibration](calibration.md)).
5. Set a **sweep** range that brackets the minimum, and (for the optimizer) an `[mdo]` table.

A good preset has: a `name`; a one-line comment at the top saying what it represents; a comment on
every non-obvious number with its source (a book and section, a data sheet, or "assumed"); and unit strings
rather than bare SI numbers wherever the reader would think in feet or knots.

```toml
# Medium business jet, 8 pax. Aerodynamics: Raymer 6th ed. Ch. 12 buildup for a clean wing,
# K1 from AR 8.5, e 0.85. Weights calibrated to a reference aircraft of similar class.
name = "Business jet (draft)"
units = "imperial"

[aero]
cd0 = 0.021          # clean, component buildup
k1  = 0.047          # 1/(pi * 8.5 * 0.85)
```

## Keeping several variants

Put variants of a design in sibling files with a common prefix (`bizjet-baseline.toml`,
`bizjet-bigger-wing.toml`) and run them in a loop ([scripting patterns](../reference/cli.md)). To
compare two presets, diff them: TOML is plain text, so `fc a.toml b.toml` (Windows) or any diff tool
shows exactly what changed.

## Planned: presets in the app

:::{admonition} Planned
:class: planned
The app will gain a preset library: a list of bundled and user presets (stored in your user folder),
*Save as preset*, *Duplicate*, *Revert to preset*, a per-slider marker showing the preset's value and a
"changed from preset" count, an in-window editor for constraints and the mission, and a diff view
against the preset. Constraint and mission editing, and help links (every slider's `?` opens its entry in the
[Parameter glossary](../reference/parameters.md); see the [help map](../reference/help-map.md)), come
with it. Until then, project files and the sliders do the same job.
:::
