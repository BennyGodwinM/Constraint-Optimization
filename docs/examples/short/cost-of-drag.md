# The cost of drag

**Question.** What is a dirtier aircraft worth? Raise `cd0` from 0.020 to 0.026.

```toml
[aero]
cd0 = 0.026
```

```{literalinclude} /_generated/short/dirty.txt
:language: text
```

Compare with the baseline (9,760 lb, 71.3 psf, T/W 0.883): takeoff weight rises **6 %** to
10,320 lb; T/W goes to 0.935 and the optimum moves to a higher wing loading (74.6 versus 71.3 psf in
the new run). The takeoff constraint stays active.

**How to get this without re-running.** The optimizer's sensitivities give it directly. The
elasticity of takeoff weight to `aero.cd0` is in `mdo_sensitivities.csv`; for a 30 % change
the linear estimate is close. Try:

```console
$ acd-mdo run examples\fighter.toml --out out
$ findstr "aero.cd0" out\mdo_sensitivities.csv
```

For a systematic version, see [A parametric study](parametric-study.md).
