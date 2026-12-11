# Desktop app reference

The [tour](../getting-started/tour.md) explains the window; this page is the compact reference.

## Controls

| Control | Effect |
|---|---|
| **Open…** (Windows) | File picker for a `.toml` project |
| Path box and **Load** | Load the project at the typed path |
| **Reset to example** | Reload the bundled fighter |
| **Units** | SI or Imperial display |
| **Minimize** | Objective: takeoff, empty or fuel weight |
| Aerodynamics sliders | CD0, K1, CLmax clean, takeoff and landing ([glossary](parameters.md)) |
| Weights sliders | payload, fixed fraction, wing kg/m², engine T/W |
| **Export report (HTML, CSV)** | Write `acd-report\` in the current directory |

## Plot interactions

| Gesture | Constraint diagram | 3D surface |
|---|---|---|
| Drag | Pan | Rotate |
| Scroll | Zoom | Zoom (0.3× to 4×) |
| Double-click | Reset view | |
| Hover | Coordinates of the point under the cursor | |
| Click a legend entry | Hide or show that line | |

## Startup

`acd-ui surface` and `acd-ui buildup` open on those tabs. (The first argument selects the tab; used by the
guide's screenshot script.)

## Behaviour

* **Live solve.** Each change starts a re-solve on a worker thread. Results carry a generation number; any result
  older than the latest request is discarded, so fast slider drags never display stale data.
* **Threads.** The solver uses all cores (Rayon); set `RAYON_NUM_THREADS` to limit it.
* **What it solves.** The Rust engine only: constraint diagram, design point, surface, buildup. OpenMDAO
  studies are run from `acd-mdo` today ({bdg-warning}`planned` for the app).
