# Layouts and lift systems

A **layout** describes the airframe arrangement; a **lift system** adds powered lift or a vertical-takeoff
requirement. Both are data: ACD keeps your *conventional* baseline (your `[aero]`, `[masses]` and
constraints) and applies explicit multipliers, so you can see what a different arrangement does to the
design point, and edit every multiplier.

```toml
layout = "canard"            # shorthand, or a [layout] table with overrides
```

| `layout` | Meaning |
|---|---|
| `conventional` (default) | Wing and aft tail |
| `canard` | Foreplane instead of an aft tail |
| `tandem_wing` | Two lifting wings |
| `flying_wing` | No fuselage and no tail |
| `blended_wing_body` | Wing and body merged |
| `twin_boom` | Twin tail booms |

| `lift_system` | Meaning |
|---|---|
| `none` (default) | Conventional takeoff and landing |
| `stol` | Adds ground-roll limits for short takeoff and landing |
| `lift_plus_cruise` | Separate lift rotors and cruise propulsor, with a hover requirement |
| `tiltrotor` | Rotors that tilt, with a hover requirement |
| `vectored_thrust` | Engine thrust vectored for lift, with a hover requirement |

## What a layout changes

* **Aerodynamics**: multipliers on $C_{D0}$ and $K_1$ (induced drag) and on the three $C_{L\max}$ values (trim loss included).
* **Weights**: the tail is removed from the fixed fraction, the wing structure mass is scaled, and a
  whole-airframe factor applies to the statistical models; a lift system adds a mass fraction of $W_0$.
* **Extra constraints**: STOL ground-roll limits, and a hover constraint for VTOL systems. The hover power per unit weight
  follows actuator-disk theory, $P/W = m\,\sqrt{DL/(2\rho)}/FM$ with disk loading $DL$, figure of merit $FM$ and margin $m$.

## Provenance: what is sourced and what is a placeholder

Every number carries a provenance. **Sourced or derived** values come from a table in a book that was read. For instance
the $C_{D0}$ and $K$ ratios of the flying wing and blended wing body come from
{cite:t}`torenbeek2013` Table 5.2 (the comparison of the conventional, flying-wing, blended-wing-body and
double-body concepts at Mach 0.85 and 35,000 ft). For several layouts no usable number was found in the books, so the value is an
**editable engineering placeholder**. Treat the layout results as *what-if* studies that show direction
and rough size, not as predictions, and override a coefficient in the `[layout]` table whenever you have
better data (wind-tunnel results, a CFD run, a similar aircraft).

Layout sections of the Editor expose every override: `cd0_factor`, `k1_factor`, the three `cl_max_*_factor`, `delta_cd0`,
`fixed_fraction_factor`, `wing_mass_factor`, `empty_weight_factor`, `lift_system_fraction`, and for lift systems the STOL distance,
`hover_margin`, `disk_loading`, `figure_of_merit` and `lift_power_specific`.

See the short example [Compare weight models and layouts](../examples/short/layouts-and-weights.md) and the example
files `examples/layout_*.toml`.
