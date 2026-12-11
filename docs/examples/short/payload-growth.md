# Payload growth

**Question.** If payload grows by 44 % (1,800 to 2,600 kg), does takeoff weight grow by 44 %?

```toml
[masses]
payload = "2600 kg"
```

```{literalinclude} /_generated/short/heavy-payload.txt
:language: text
```

**Reading it.** Takeoff weight is 14,097 lb versus 9,760 lb: **exactly +44.4 %**, the same as
the payload. In this model every other term is a fraction of takeoff weight, so the aircraft
scales geometrically: W/S and T/W are unchanged (71.3 psf and 0.883) and only the wing area grows
(137 to 198 ft²). That is why the optimizer reports an elasticity of exactly 1.000 for
`masses.payload`.

Real aircraft do not scale this way (structure fractions change with size, and engines come in
discrete sizes), which is why [calibration](../../workflow/calibration.md) matters and why the
component weight models are on the roadmap.
