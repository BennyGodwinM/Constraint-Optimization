# Help map for the app

This page is the contract between the desktop app and this guide: for each control in the window, the
page and anchor that explains it. Page paths and the `help-` anchors on the
[Parameter glossary](parameters.md) are **stable**: they will not be renamed, so the app can link to
them. The site lives at <https://bennygodwinm.github.io/Constraint-Optimization/>.

## Windows and tabs

| App element | Guide page |
|---|---|
| Whole window | `getting-started/tour.html` |
| Constraint diagram tab | `getting-started/tour.html#tab-constraint-diagram` and `workflow/reading-results.html` |
| 3D weight surface tab | `getting-started/tour.html#tab-3d-weight-surface` and `theory/sizing.html` |
| Buildup tab | `getting-started/tour.html#tab-buildup` and `workflow/reading-results.html#the-buildup` |
| Units drop-down | `reference/parameters.html#help-units` |
| Minimize drop-down | `reference/parameters.html#help-objective` |
| Export report | `workflow/reports.html` |
| Load, Open…, Reset to example | `workflow/presets.html` |

## Sliders

| Slider | Anchor on `reference/parameters.html` |
|---|---|
| CD0 | `#help-cd0` |
| K1 | `#help-k1` |
| CLmax clean | `#help-clmax-clean` |
| CLmax takeoff | `#help-clmax-takeoff` |
| CLmax landing | `#help-clmax-landing` |
| payload | `#help-payload` |
| fixed fraction | `#help-fixed-fraction` |
| wing kg/m² | `#help-wing-mass` |
| engine T/W | `#help-engine-specific` |

## Plot elements

| Element | Guide page |
|---|---|
| A constraint curve | `theory/master-equation.html` and `theory/constraints.html` |
| "feasible above" envelope | `getting-started/concepts.html` |
| Dashed vertical wing-loading limit | `theory/constraints.html#constraint-landing` and `#constraint-stall` |
| Design point | `theory/sizing.html#the-design-point-search` |
| "Unreachable" margin | `theory/constraints.html#constraint-reachability` |
| Weight breakdown | `theory/sizing.html` |

## Stability policy

* Pages and `help-` anchors are only added, never renamed. If a page must move, a redirect stays at
  the old path.
* Other heading anchors are generated from heading text and may change; link to the `help-` and
  `constraint-` anchors, or to the page.
* The site is versioned by release: `.../Constraint-Optimization/` is the latest; a release's
  guide is also attached to the release as a PDF.
