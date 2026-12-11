# Engine lapse

**Question.** The fighter's engine holds its rated thrust up to a total temperature ratio of 1.0
(`throttle_ratio = 1.0`). What if the temperature limit bites earlier, at 0.9 (a hot day or a
lower turbine temperature limit)?

```toml
[propulsion]
kind = "low_bypass_max"
throttle_ratio = 0.9
```

```{literalinclude} /_generated/short/hot-engine.txt
:language: text
```

**Reading it.** Takeoff weight rises **17 %** to 11,382 lb and T/W from 0.883 to 1.308: the lapse
falls everywhere above the throttle ratio, including during the takeoff run, so the engine
must be 48 % bigger at sea level to deliver the same thrust. Now **two** constraints are active (takeoff and the specific-excess-power
requirement). The elasticity of takeoff weight to `propulsion.throttle_ratio` in the baseline
is −0.96 (the fifth entry in "top drivers" in the optimizer summary): a 1 % throttle-ratio
margin is worth about 1 % of weight. Lapse assumptions are among the most important uncertain
inputs in the whole model; see [Propulsion lapse](../../theory/propulsion.md).
