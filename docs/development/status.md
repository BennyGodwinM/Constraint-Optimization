# Status and roadmap

Version {{ version }}. Badges: {bdg-success}`available` works today; {bdg-info}`partial` partly built or partly
verified; {bdg-warning}`planned` not built yet, and any page that describes it is describing intent.

## Engine

| Feature | Status |
|---|---|
| Constraint library: cruise, turn, climb, specific excess power, ceiling | {bdg-success}`available` |
| Takeoff ground roll (Mattingly Case 6, integrated) and obstacle-clearance takeoff | {bdg-success}`available` |
| Hot-day (ISA offset) evaluation | {bdg-success}`available` |
| Balanced field, one engine inoperative | {bdg-warning}`planned` |
| Landing roll and stall | {bdg-success}`available` |
| Jet lapse models (high-bypass, low-bypass, turbojet) | {bdg-success}`available` |
| Propeller power lapse (piston, pressure ratio) | {bdg-info}`partial` piston model still to verify |
| Turbocharged / flat-rated engines, engine decks | {bdg-warning}`planned` |
| Mission (fixed, cruise, loiter, with reserve factor) | {bdg-success}`available` |
| Weight closure, simple parametric model | {bdg-success}`available` |
| Statistical empty weight: Raymer (Table 3.1), Roskam (Part I) and custom variants | {bdg-success}`available` some Roskam rows missing |
| Component weight buildups (Raymer advanced, Torenbeek, Roskam Part V) | {bdg-warning}`planned` |
| 3D weight surface, minimum search, point picking | {bdg-success}`available` |
| Units (SI and imperial display, unit strings) | {bdg-success}`available` |

## Methods, requirements and layouts

| Feature | Status |
|---|---|
| Mattingly / Nicolai master equation | {bdg-success}`available` |
| Torenbeek (Eq. 9.19, 9.25, 9.26) and Loftin / Scholz takeoff and landing, with overlays on one diagram | {bdg-success}`available` jets only |
| Raymer, Nicolai and Roskam Part I constraint sets as overlays | {bdg-warning}`planned` |
| Aircraft-class presets (fighter, trainer, transport, bomber, patrol, tactical, MALE and HALE UAS, light) | {bdg-info}`partial` many values are placeholders |
| Military requirement libraries (MIL-STD-1797 style) by aircraft class | {bdg-warning}`planned` one class at a time |
| Commercial FAR/CS 23 and 25 requirement sets | {bdg-warning}`planned` |
| Layouts: canard, tandem wing, flying wing, blended wing body, twin boom | {bdg-info}`partial` coefficients are mostly placeholders |
| Lift systems: STOL, lift plus cruise, tiltrotor, vectored thrust | {bdg-info}`partial` placeholders |

## Optimization

| Feature | Status |
|---|---|
| OpenMDAO optimizer with exact derivatives, KKT, multipliers | {bdg-success}`available` |
| Sensitivities, multistart, parametric, Pareto, extra design variables | {bdg-success}`available` |
| Wing geometry design variables (aspect ratio, sweep, thickness) with Korn wave drag | {bdg-info}`partial` weight scalings flagged for verification |
| Optimizer in the desktop app | {bdg-success}`available` |
| Multi-objective trade study (Rust solver) in the app and CLI | {bdg-success}`available` |

## Interfaces and output

| Feature | Status |
|---|---|
| `acd` CLI (run, pareto, check, example, classes, new, tools, mdo, engine) | {bdg-success}`available` |
| `acd-mdo` CLI | {bdg-success}`available` |
| Desktop app: Overview, Editor, Diagram, 3D surface, Buildup, Trade study, OpenMDAO, Tools, Reports | {bdg-success}`available` |
| In-app guide, Quick tour, themes, preset library with undo | {bdg-success}`available` |
| HTML, JSON, CSV, PDF and Excel reports | {bdg-success}`available` |
| LaTeX and Markdown reports of a project | {bdg-warning}`planned` |
| External tools: CalculiX, MYSTRAN | {bdg-info}`partial` partly verified formats |
| External tools: ASWING, DUST, MBDyn | {bdg-info}`partial` template decks only |
| Windows release (exe, bundled Python) | {bdg-success}`available` |
| Other platforms | {bdg-warning}`planned` not a goal for now |

## Known issues

* The Rust engine's one-dimensional search handles only the three weight objectives; wing area and installed thrust are
  objectives of the trade study and of `acd-mdo`.
* Torenbeek's and Loftin's formulations apply to jets; for propeller aircraft they fall back to the master equation.

## How this guide stays honest

* Every number in the examples is produced by running the programs (`docs/tools/run_examples.py`) and
  every figure by `docs/tools/make_figures.py`; screenshots are captured from the real app
  (`docs/tools/capture_screenshots.sh`).
* When a feature lands, change its badge here and on its pages, and re-run the tools.
