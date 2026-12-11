# Status and roadmap

Version {{ version }}. Badges: {bdg-success}`available` works today; {bdg-info}`partial` partly built;
{bdg-warning}`planned` not built yet, and any page that describes it is describing intent.

## Engine

| Feature | Status |
|---|---|
| Constraint library: cruise, turn, climb, specific excess power, ceiling | {bdg-success}`available` |
| Takeoff ground roll (Mattingly Case 6, integrated) | {bdg-success}`available` |
| Takeoff obstacle clearance (air distance), balanced field, OEI | {bdg-warning}`planned` |
| Landing roll and stall | {bdg-success}`available` |
| Jet lapse models (high-bypass, low-bypass, turbojet) | {bdg-success}`available` |
| Propeller power lapse (piston, pressure ratio) | {bdg-info}`partial` piston model still to verify |
| Turbocharged / flat-rated engines, hot-day offsets, engine decks | {bdg-warning}`planned` |
| Mission (fixed, cruise, loiter, with reserve factor) | {bdg-success}`available` |
| Weight closure (parametric placeholder) | {bdg-info}`partial` |
| Component weight methods (Raymer, Roskam, Torenbeek) | {bdg-warning}`planned` |
| 3D weight surface and minimum search | {bdg-success}`available` |
| Units (SI and imperial display, unit strings) | {bdg-success}`available` |

## Methods and requirements

| Feature | Status |
|---|---|
| Mattingly / Nicolai master equation | {bdg-success}`available` |
| Raymer, Torenbeek, Gudmundsson overlays on one diagram | {bdg-warning}`planned` |
| Military requirement libraries (MIL-STD-1797 style) by aircraft class | {bdg-warning}`planned` |
| Commercial FAR/CS 23 and 25 requirement sets | {bdg-warning}`planned` |
| All fixed-wing classes with preset requirement sets | {bdg-warning}`planned` one class at a time |
| Unconventional layouts (canard, flying wing, blended wing body, tandem, twin boom, V/STOL) | {bdg-warning}`planned` one at a time |

## Optimization

| Feature | Status |
|---|---|
| OpenMDAO optimizer with exact derivatives, KKT, multipliers | {bdg-success}`available` |
| Sensitivities, multistart, parametric, Pareto, extra design variables | {bdg-success}`available` |
| Optimizer in the desktop app | {bdg-warning}`planned` |
| Geometry design variables (aspect ratio, sweep, taper) | {bdg-warning}`planned` |
| Multi-objective selection in the app; drag-to-pick on the surface | {bdg-warning}`planned` |

## Interfaces and output

| Feature | Status |
|---|---|
| `acd` CLI | {bdg-success}`available` |
| `acd-mdo` CLI | {bdg-success}`available` |
| Desktop app: diagram, surface, buildup, sliders | {bdg-success}`available` |
| App: constraint and mission editing, preset library, in-app help | {bdg-warning}`planned` |
| HTML, JSON, CSV reports | {bdg-success}`available` |
| PDF, Excel, LaTeX, Markdown reports | {bdg-warning}`planned` |
| External tools: ASWING, DUST, MBDyn, MYSTRAN, CalculiX | {bdg-warning}`planned` |
| Windows release (exe, bundled Python) | {bdg-success}`available` |
| Other platforms | {bdg-warning}`planned` not a goal for now |

## Known issues

* The app's sliders clamp the project to their range when the panel is drawn ([tour](../getting-started/tour.md)).
* The Rust engine's one-dimensional search handles only the three weight objectives.

## How this guide stays honest

* Every number in the examples is produced by running the programs (`docs/tools/run_examples.py`) and
  every figure by `docs/tools/make_figures.py`; screenshots are captured from the real app
  (`docs/tools/capture_screenshots.sh`).
* When a feature lands, change its badge here and on its pages, and re-run the tools.
