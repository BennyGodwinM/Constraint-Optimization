# A parametric study

**Question.** How does the optimum change as CD0 sweeps from 0.018 to 0.026?

In the `[mdo]` table of the project (or with `--set`):

```toml
[mdo]
parametric = [ { param = "aero.cd0", values = [0.018, 0.020, 0.022, 0.026] } ]
```

```{literalinclude} /_generated/short/param-table.txt
:language: text
:caption: From mdo_parametric.csv
```

**Reading it.** Takeoff weight rises by about 1 % per 0.001 of CD0 (9,578 lb at 0.018,
10,320 lb at 0.026). Because each point is a full re-optimization, the table also shows how
the design point *moves* (W/S rises from 70.1 to 74.6 psf, T/W from 0.87 to 0.94).
A parametric study is exact for any size of change; the sensitivity gives the slope for free.
Use sensitivities to find which inputs deserve a study, and studies to quantify them.

Studies can sweep **any** input path (see [`[mdo]`](../../reference/mdo-table.md)), including
`constraints.0.distance` (takeoff distance), `mission.1.range`, or `masses.payload`.
The [airlifter](../full/airlifter.md) and [UAV](../full/male-uav.md) examples do so.
