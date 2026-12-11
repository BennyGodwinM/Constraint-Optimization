# Output files

## `acd run --out DIR`

`solution.json`
: The complete Rust result.

  | Key | Contents |
  |---|---|
  | `name`, `axis_label`, `objective_label` | Labels |
  | `constraint_names` | Names of the thrust-type constraints, in the order of `per_constraint` |
  | `wing_loading_limit`, `wing_loading_driver` | The lowest ceiling (N/m²) and the constraint that sets it |
  | `wing_loading_limits` | `[name, N/m²]` for every stall and landing constraint |
  | `curve` | List over wing loading: `ws`, `required` (null if infeasible), `driver`, `per_constraint`, `objective` |
  | `surface` | `ws`, `loading` axes and `objective` flattened as `[i * len(ws) + j]` for `loading[i]`, `ws[j]`, null where infeasible |
  | `design` | `ws`, `loading`, `objective`, `wing_area`, `installed` (N or W), `active`, `per_constraint`, `sized` (`w0`, `payload`, `fuel`, `wing`, `engine`, `fixed`, `empty`, `mission`); `null` if no feasible point |

`curve.csv`
: `ws_N_m2, required_loading, driver, objective` along the envelope.

`surface.csv`
: `ws_N_m2, loading, objective`; empty where infeasible.

`report.html`
: The self-contained report ([Reports](../workflow/reports.md)).

## `acd-mdo run --out DIR`

`mdo.json`
: The complete optimizer result.

  | Key | Contents |
  |---|---|
  | `engine` | Versions of OpenMDAO, NumPy, SciPy |
  | `status`, `solver` | Success flag, iterations, message, seconds |
  | `design` | The optimum: `ws`, `loading`, `objective`, weights, `mission` |
  | `constraints` | For each: `name`, `kind` (`loading`, `wing_loading`, `reachability`, `closure`), `g`, `active`, `multiplier`, `required`, `margin_percent` |
  | `kkt` | `stationarity`, `max_violation`, `complementarity`, `active_bounds`, `satisfied` |
  | `sensitivities` | For every input: `param`, `label`, `value`, `derivative`, `elasticity` |
  | `derivative_check` | Method, maximum errors, worst pair, `ok` |
  | `multistart`, `pareto`, `parametric` | Study results |
  | `reference` | Comparison with the Rust engine |
  | `envelope` | The envelope used for the starting point |

`mdo_constraints.csv`, `mdo_sensitivities.csv`, `mdo_pareto.csv`, `mdo_parametric.csv`
: The tables, in SI. Present only if the corresponding study was run.

`mdo_report.html`
: The self-contained optimizer report.

## From the desktop app

The **Reports** tab writes the formats you tick (PDF summary, PDF full buildup, Excel workbook, HTML, JSON, CSV) into the output folder you choose.
The file names are the same as for `acd run --format`; see [Reports](../workflow/reports.md).
