# Command line

ACD has three executables. All are single files with no installer.

| Program | Purpose |
|---|---|
| `acd` | The fast Rust solver: constraint diagram, design point, reports |
| `acd-mdo` | The OpenMDAO optimizer: multipliers, sensitivities, Pareto, parametric studies |
| `acd-ui` | The desktop app ([tour](../getting-started/tour.md)) |

Exit status is 0 on success and 1 on error; errors are printed to standard error as
`error: <message>`.

(cli-acd)=
## `acd`

```{literalinclude} /_generated/cli/acd-help.txt
:language: text
```

(cli-acd-run)=
### `acd run`

```{literalinclude} /_generated/cli/acd-run-help.txt
:language: text
```

Solves the project and prints the summary. The solve time and thread count are printed on the
first line; the solver uses every logical core. With `--out DIR` it creates `DIR` if needed and
writes the four [output files](outputs.md). `--units` changes only the display, never the files.

**Example.**

```console
$ acd run examples/turboprop_trainer.toml --units si --out out
```

```{literalinclude} /_generated/turboprop_trainer/run-si.txt
:language: text
```

(cli-acd-check)=
### `acd check`

```{literalinclude} /_generated/cli/acd-check-help.txt
:language: text
```

Parses and validates a project without solving: syntax, unit strings, required fields, and the
sanity rules (at least one constraint, `0 < ws_min < ws_max`, grids of at least 5 points,
positive `cd0` and `k1`, `beta` in (0, 1.2]).

```{literalinclude} /_generated/fighter/check.txt
:language: text
```

(cli-acd-example)=
### `acd example`

```{literalinclude} /_generated/cli/acd-example-help.txt
:language: text
```

Prints the bundled fighter project to standard output, as a starting point:

```console
$ acd example > mine.toml
```

(cli-acd-mdo)=
## `acd-mdo`

```{literalinclude} /_generated/cli/acd-mdo-help.txt
:language: text
```

### `acd-mdo run`

```{literalinclude} /_generated/cli/acd-mdo-run-help.txt
:language: text
```

`--set KEY=VALUE` overrides an option of the project's [`[mdo]` table](mdo-table.md) for one run,
for example `--set multistart=16 --set optimizer=COBYLA --set objective=wing_area`. Values are
parsed as JSON when possible (numbers, `true`, lists, objects), otherwise taken as strings. `--json` prints the full result
instead of the summary, which is useful in scripts:

```console
$ acd-mdo run examples/fighter.toml --json | jq .design.objective
```

The summary lines are explained under [Optimizing](../workflow/optimizing.md).

### `acd-mdo engine`

```{literalinclude} /_generated/cli/acd-mdo-engine-help.txt
:language: text
```

Prints which Python and which engine package will be used, and the versions of OpenMDAO, SciPy
and NumPy, as JSON. Use it first when `acd-mdo` cannot start:

```{literalinclude} /_generated/engine.txt
:language: json
```

## Environment variables

| Variable | Meaning |
|---|---|
| `ACD_PYTHON` | Path to the Python interpreter `acd-mdo` should use |
| `ACD_MDO_ENGINE` | Folder containing the `acd_mdo` Python package |
| `RAYON_NUM_THREADS` | Limit the number of solver threads of `acd` and `acd-ui` |

## Scripting patterns

**Batch several projects.**

```powershell
Get-ChildItem projects\*.toml | ForEach-Object {
  acd run $_.FullName --out "out\$($_.BaseName)"
}
```

**Collect every design point into one table** (Python):

```python
import json, pathlib
rows = []
for f in pathlib.Path("out").glob("*/solution.json"):
    s = json.loads(f.read_text())
    d = s["design"]
    rows.append((s["name"], d["ws"], d["loading"], d["sized"]["w0"]))
```

**Fail a build when the design is infeasible.** `acd run` exits with status 0 even if no design
exists, so test the output: `design` is `null` in `solution.json` when no feasible point was found.
