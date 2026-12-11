# Optimizer choice

**Question.** Does the optimizer matter?

```console
$ acd-mdo run examples\fighter.toml --set optimizer=COBYLA
```

```{literalinclude} /_generated/short/cobyla.txt
:language: text
:caption: COBYLA (derivative-free)
```

```{literalinclude} /_generated/short/multistart.txt
:language: text
:caption: SLSQP with 16 Latin-hypercube starts
```

**Reading it.** COBYLA reaches the same optimum as SLSQP. Sixteen starting points all end at one
distinct optimum, which is what we expect for these smooth problems. If a study did report two or
more distinct optima, treat that as a prompt to look at the constraint diagram: two constraints
probably trade places along the envelope. See
[Theory: optimization](../../theory/optimization.md).
