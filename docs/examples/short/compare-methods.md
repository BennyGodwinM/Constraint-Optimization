# Compare constraint methods

**Question.** How much do the textbook formulations disagree for my aircraft?

Set `method` at the top level of the project file (or tick **Overlay methods on the diagram** in the app).

```toml
objective = "takeoff_weight"
method = "torenbeek"          # "mattingly" (default), "torenbeek" or "loftin"
```

The three runs of the fighter:

```{literalinclude} /_generated/short/method-mattingly.txt
:language: text
:lines: 1-6
```

```{literalinclude} /_generated/short/method-torenbeek.txt
:language: text
:lines: 1-6
```

```{literalinclude} /_generated/short/method-loftin.txt
:language: text
:lines: 1-6
```

**Reading it.** Mattingly integrates the ground roll with the real thrust lapse: takeoff at 1,500 ft is
the active constraint, 9,760 lb at 71.3 psf. Torenbeek (Eq. 9.19) and Loftin (Eq. 5.10) are formulations for
transports; for this fighter they ask for less thrust at takeoff, so the 500 ft/s specific excess power requirement
takes over and the design moves to a much lower wing loading (59.4 and 57.3 psf) and a heavier aircraft (10,280 and 10,480 lb). The spread of
about 7 % in weight and 14 psf in wing loading is the model uncertainty of the *takeoff* requirement. If your design
point would change materially between methods, check that requirement against data for your aircraft before trusting any
single curve. See [Methods and perspectives](../../theory/methods.md).

:::{figure} /_static/screenshots/ui-methods-overlay.png
:alt: The three methods overlaid in the app
:class: screenshot

In the app, the same comparison as an overlay.
:::
