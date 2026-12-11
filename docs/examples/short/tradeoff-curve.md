# A trade-off curve

**Question.** How much takeoff weight does a smaller engine cost?

Add a Pareto study between takeoff weight and installed thrust, from the command line:

```console
$ acd-mdo run examples\fighter.toml --out out --set "pareto={\"objectives\":[\"takeoff_weight\",\"installed\"],\"points\":5}"
```

(In PowerShell and `cmd` the quoting of JSON is awkward. It is easier to put it in the project
file: `pareto = { objectives = ["takeoff_weight", "installed"], points = 5 }` in the `[mdo]` table.)

```{literalinclude} /_generated/short/pareto-table.txt
:language: text
:caption: Pareto front from mdo_pareto.csv (converted to imperial)
```

**Reading it.** Moving along the front, each row is the lightest aircraft with at most that
much installed thrust. Cutting installed thrust by 8.5 % (8,622 to 7,892 lbf) costs only
**0.3 %** in takeoff weight (9,760 to 9,788 lb): the aircraft trades wing loading (71.3 to 65.9
psf, a bigger wing) for thrust, and the weight objective is flat there. A small engine is
nearly free in weight terms. Whether it is acceptable in other terms (acceleration, cost,
fuel burn) is for you to judge: that is what the front is for.

:::{figure} /_static/figures/pareto-turboprop_trainer.png
:alt: Pareto front for the turboprop trainer
:class: screenshot

The same study for a longer front: the turboprop trainer.
:::
