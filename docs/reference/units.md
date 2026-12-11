# Units

**Internally, ACD is SI.** Project files, JSON and CSV outputs are in SI. Inputs may be written as
a plain number (taken as SI) or a string with a unit; display units (SI or imperial) affect only the
screen and the HTML report.

## Accepted units

| Quantity | Units |
|---|---|
| Length | `m`, `km`, `ft`, `in`, `nmi` (or `nm`), `mi` |
| Speed | `m/s`, `kt` (`kts`), `km/h` (`kph`), `mph`, `ft/s` (`fps`), `ft/min` (`fpm`) |
| Mass | `kg`, `g`, `lb` (`lbm`) |
| Force | `N`, `kN`, `lbf` |
| Time | `s`, `min`, `h` (`hr`) |
| Area | `m2`, `ft2` |
| Wing loading | `N/m2` (`Pa`), `psf` (`lbf/ft2`), `kg/m2` |
| Fuel consumption | `1/s`, `1/h` (`1/hr`), `lb/lbf/h` |

A quantity is a number, a space, and a unit: `"5000 ft"`. The dimension is checked: writing
`altitude = "5000 kg"` is an error ("unit 'kg' is not a Length").

## Display units

| Quantity | SI | Imperial |
|---|---|---|
| Length | m | ft |
| Speed | m/s | kt |
| Mass | kg | lb |
| Force | kN | lbf |
| Time | h | h |
| Area | m² | ft² |
| Wing loading | N/m² | psf |
| Fuel consumption | 1/h | 1/h |

:::{note}
Mass is shown in **lb** or **kg** and treated as weight in the equations by multiplying by
$g_0 = 9.80665$ m/s². The `psf` conversion is lbf/ft², so the wing loading in psf equals the
weight in lb divided by the area in ft². Power loading P/W is in W/N in both systems.
:::

## Quantities that have no unit

`cd0`, `k1`, `k2`, `cl_max_*`, `beta`, `n`, `mach`, `fixed_fraction`, `eta`, `mu`, `rotation_time`
(seconds, bare number), `decel_g` (in g), `throttle_ratio`, and the `fraction` of a fixed
mission segment are plain numbers.
