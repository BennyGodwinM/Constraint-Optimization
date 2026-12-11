# High-lift devices

**Question.** What do leading-edge and trailing-edge devices that raise `cl_max_takeoff` from
2.0 to 2.6 buy?

```toml
[aero]
cl_max_takeoff = 2.6
```

```{literalinclude} /_generated/short/high-lift.txt
:language: text
```

**Reading it.** Takeoff weight falls from 9,760 lb to 9,136 lb (**6.4 %**), T/W from 0.883 to 0.789.
The optimum wing loading rises from 71.3 to 81.7 psf, up against the stall limit (81.9 psf):
once takeoff is easy, the stall speed requirement is what stops the wing getting any smaller. This
number is a *ceiling on what the devices are worth*: they add weight and complexity that the
model does not count. Compare it with the extra mass of the devices before deciding.

The change appears directly in the diagram as a lower takeoff line:

:::{figure} /_static/screenshots/ui-diagram-fighter-clmax-to.png
:alt: Takeoff curve lowered by raising CLmax takeoff
:class: screenshot

The same experiment in the app: drag the *CLmax takeoff* slider.
:::
