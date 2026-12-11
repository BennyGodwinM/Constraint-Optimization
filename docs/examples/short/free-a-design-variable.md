# Free a design variable

**Question.** What if `cl_max_takeoff` is a design choice between 1.6 and 2.4 instead of fixed
at 2.0?

```toml
[mdo]
design_variables = [ { param = "aero.cl_max_takeoff", lower = 1.6, upper = 2.4 } ]
```

```{literalinclude} /_generated/short/dv.txt
:language: text
```

**Reading it.** The optimizer takes the variable to its **upper bound** (2.4: "active bounds:
p__aero__cl_max_takeoff upper") and takeoff weight falls to 9,301 lb. It will always do so,
because the model attaches no weight or complexity penalty to a better flap system: more lift
is free. The active bound tells you the model has no opinion about the answer, so *you* do:
the right bound is the best flap system you can build for the money and mass, and the right
way to choose it is to cost out the options at several values with a
[parametric study](parametric-study.md).

Note the last line of the output, "+4.7 % vs Rust": the Rust engine does not know about the
freed variable, so its optimum (with CLmax 2.0) is not the same problem. The comparison
is meaningful only when no design variables are freed.
