# Change a requirement

**Question.** The baseline fighter needs a 1,500 ft takeoff. What if the field allows 2,500 ft?

**Edit** the takeoff constraint (the name is only a label):

```toml
[[constraints]]
name = "Takeoff 2500 ft"
type = "takeoff_roll"
altitude = "0 ft"
distance = "2500 ft"
```

**Run** `acd run examples\fighter.toml` before and after:

```{literalinclude} /_generated/fighter/run.txt
:language: text
:caption: Baseline, 1,500 ft
```

```{literalinclude} /_generated/short/takeoff-2500.txt
:language: text
:caption: 2,500 ft
```

**Reading it.** Takeoff weight falls from 9,760 lb to 9,053 lb (7 %): T/W from 0.88 to 0.76. The
design point *slides to the wing-loading limit* (81.9 psf, the 110 kt stall) and the **active
constraint changes** to the specific-excess-power requirement (*Ps 500 ft/s*). That requirement
now sets the engine; relaxing the takeoff further would save nothing. This is the practical
meaning of an active constraint: only the one that is active costs you anything.
