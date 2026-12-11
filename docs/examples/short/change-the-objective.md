# Change the objective

**Question.** Does the same requirement set give the same aircraft if we minimize something
else?

In the project file, `objective` can be `takeoff_weight`, `empty_weight` or `fuel_weight`; the
optimizer adds `wing_area` and `installed` thrust. Try fuel first:

```toml
objective = "fuel_weight"
```

```{literalinclude} /_generated/short/fuel-objective.txt
:language: text
:caption: acd run with objective = "fuel_weight"
```

Now wing area with the optimizer:

```console
$ acd-mdo run examples\fighter.toml --set objective=wing_area
```

```{literalinclude} /_generated/short/wing-area.txt
:language: text
```

**Reading it.** Both the fuel and the wing-area objectives push the design to the wing-loading
limit set by the 110 kt stall (81.9 psf), at T/W = 1.04, compared with 71.3 psf and 0.88 for minimum
takeoff weight. The takeoff weight at that point (about 9,850 lb, from the buildup line) is only 1 %
above the weight optimum: the *objective you pick changes the aircraft*, but here the weight
minimum is a flat valley, so choosing a smaller wing costs little weight.

:::{tip}
Look at the **3D weight surface** for the objective you pick: a flat valley means the objective
does not distinguish designs much, and you can choose based on something else (ride quality, cost,
a standard wing size).
:::
