# A tour of the window

The desktop app, `acd-ui.exe`, has one window: a control panel on the left and three tabs on
the right. It is built with [egui](https://github.com/emilk/egui), draws everything itself, and
looks the same on every machine. Anything that changes re-solves the project on a background
thread, so the window never freezes; if you drag a slider faster than the solver can follow,
stale results are dropped and only the newest one is shown.

:::{figure} /_static/screenshots/ui-diagram-fighter.png
:alt: The app window, annotated by region in the text
:class: screenshot
:name: fig-window

The window: control panel on the left, tabs and plot on the right.
:::

## The control panel

**Project.** The name of the loaded project, a path box with a **Load** button (type or paste the
path of a `.toml` project), an **Open…** file picker (Windows), and **Reset to example**, which
reloads the bundled fighter. Loading a project also sets the display units to the project's
`units` setting.

**Units.** *SI* or *Imperial*. This changes only what is displayed; the project file and the
engine always work in SI. Slider labels, axes and the buildup table all follow. See
[Units](../reference/units.md).

:::{figure} /_static/screenshots/ui-diagram-fighter-si.png
:alt: The same diagram in SI units
:class: screenshot

The fighter again with *Units* set to SI: wing loading is in N/m² and the payload slider in kg.
:::

**Minimize.** The objective: takeoff weight, empty weight or fuel weight. Changing it re-solves
and moves the design point to the minimum of the new objective along the same envelope.

:::{figure} /_static/screenshots/ui-objective-menu.png
:alt: The Minimize drop-down open
:class: screenshot

The *Minimize* drop-down. Wing area and installed power are available as objectives in the
optimizer (`acd-mdo`); the app will add them with multi-objective selection.
:::

**Aerodynamics.** Sliders for the drag polar and lift limits: **CD0** (zero-lift drag), **K1**
(induced-drag factor), and **CLmax** for clean, takeoff and landing configurations.

**Weights.** **payload** (in the display unit), **fixed fraction** (everything else that scales
with takeoff weight), **wing kg/m²** (wing structural mass per unit area), and **engine T/W**
(installed engine thrust-to-weight, or W/N for propeller aircraft).

**Export report (HTML, CSV).** Writes `report.html`, `curve.csv`, `surface.csv` and
`project.toml` (the project as currently set by the sliders) into an `acd-report` folder in the
current directory, and shows the full path in the status line underneath.

:::{warning}
The sliders have fixed ranges. Today, a project value outside a slider's range is clamped to
the range the moment the panel is drawn, which changes the project. Check the slider values
after loading a project with unusual numbers (for example a turboprop with
`engine_specific = 450`), and use the CLI for such projects until the ranges adapt to the loaded
values. This is tracked as a UI issue.
:::

(tab-constraint-diagram)=
## Tab: Constraint diagram

Wing loading W/S on the horizontal axis; required T/W (or P/W) on the vertical axis.

* Each **coloured line** is one thrust-type constraint (cruise, turn, climb, specific excess
  power, ceiling, takeoff). The aircraft must sit **above** every line.
* The **thick green line**, "feasible above", is the envelope: the highest requirement at each
  wing loading.
* **Dashed vertical lines** are wing-loading ceilings from stall and landing constraints. The
  aircraft must sit to the **left** of them.
* The **yellow dot** is the design point: the minimum of the objective along the envelope.
* Hover for coordinates, drag to pan, scroll to zoom, double-click to reset the view; click an
  entry in the legend to hide a line.

Read the diagram like a map. The green line to the left of the design point falls as wing
loading rises, then climbs again; the point sits where the weight benefit of a small wing balances
the thrust the takeoff constraint demands.

(tab-3d-weight-surface)=
## Tab: 3D weight surface

:::{figure} /_static/screenshots/ui-surface-rotated.png
:alt: The 3D surface of takeoff weight over wing loading and thrust-to-weight, rotated
:class: screenshot
:name: fig-surface-tour

The surface after dragging to rotate. The white curve is the constraint envelope draped on the
surface; the dot is the minimum.
:::

The height of the surface is the chosen objective (takeoff weight by default) at every
combination of wing loading and thrust loading. Only the **feasible region** is drawn: where the
loading is high enough to meet every constraint. The envelope from the 2D diagram appears as the
white curve along the lower edge, because adding more thrust than required only adds weight. The
dot marks the minimum, with its value.

Drag to rotate, scroll to zoom. The height range is clipped at the 95th percentile so that a steep
wall near an infeasible edge does not flatten the interesting region.

(tab-buildup)=
## Tab: Buildup

:::{figure} /_static/screenshots/ui-buildup-fighter.png
:alt: The Buildup tab
:class: screenshot

The Buildup tab: the design point, the weight breakdown, and each constraint's margin.
:::

The design point (objective, W/S, T/W, wing area, active constraints), the weight breakdown
(payload, fuel, wing, engines, other empty weight), and the **margin** of every constraint at the
design point: how far above its requirement the aircraft sits. The active constraint shows
`+0.0 %`. An entry reading *unreachable* means the condition cannot be flown at that wing loading
(for example the lift coefficient needed exceeds CLmax).

## What the app does not do yet

The app currently exposes the Rust engine (constraint diagram, 3D surface, buildup). Running the
OpenMDAO optimizer, Pareto fronts and parametric studies from the UI, editing constraints and
the mission in the window, drag-to-pick on the surface, and the method overlays are
{bdg-warning}`planned`; use `acd-mdo` and the project file for those today. See the
[status page](../development/status.md).
