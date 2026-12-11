# Research brief: constraint analysis and sizing methods

Status: first pass, written while building v0.1. Items marked **VERIFY** were written from
memory and must be checked against the books before anyone relies on them. The books are in
Benny's Drive; each one gets its own section here as it is read. Checked so far: Mattingly,
Heiser and Pratt, *Aircraft Engine Design* 2e (Chapter 2) and Torenbeek Chapter 9.

## 1. What v0.1 implements

**Master equation (Mattingly, Heiser and Pratt; same structure as Nicolai).** Thrust loading
required at wing loading `W/S` for a steady or accelerating condition:

    T_SL/W_TO = (beta/alpha) [ q/w (K1 (n w/q)^2 + K2 (n w/q) + CD0 + CDR) + Ps/V ],   w = beta W_TO/S

Used for cruise (n = 1, Ps = 0), sustained turn (Ps = 0), climb (Ps = rate of climb),
specific excess power and ceiling. Propeller aircraft use `P/W = (T/W) V / eta`.

**Takeoff** (Mattingly, Case 6, Eqs. 2.23 to 2.26): `S_TO = S_G + S_R` with rotation `S_R = t_R V_TO`
(t_R = 3 s) and the integrated ground roll

    S_G = beta (W/S)/(rho g psi) ln{ 1 / (1 - psi k^2 beta / (CLmax (alpha T/W - beta mu))) },
    psi = CD + CDR - mu CL,  CD evaluated at CL = CLmax/k^2,  V_TO = k V_stall.

The code inverts this in closed form for T/W and checks it by numeric integration of V dV/ds in a
unit test. alpha is evaluated at 0.7 V_TO (the book uses one representative mean value; its worked
example uses M = 0.1).

*Obstacle clearance (optional `obstacle_height`, Eqs. 2.26 to 2.30).* With a height, `distance` is the
total `S_G + S_R + S_TR + S_CL` (case A, Fig. 2.7a) or `S_G + S_R + S_obs` (case B, Fig. 2.7b).
Transition radius `R = V_TO^2 / (g (n - 1))` with `n = 0.8 k^2` (CL = 0.8 CLmax); climb angle from
`sin(theta) = alpha T_SL/(beta W_TO) - q CD / (beta W/S)` with CD at CL = 0.8 CLmax and alpha at V_TO;
`S_TR = R sin(theta)` (2.27), `h_TR = R (1 - cos(theta))` (2.29), `S_CL = (h_obs - h_TR)/tan(theta)` (2.28) when
`h_obs > h_TR`, else `S_obs = R sin(theta_obs)`, `cos(theta_obs) = 1 - h_obs/R` (2.30; OCR re-derived).
Because theta depends on T/W, the required T_SL/W_TO is found by scanning up from the lift-off limit to
the first loading that meets the distance and bisecting (80 steps); no solution below T/W = 20 gives
`Impossible`. Without `obstacle_height` the result is bit-identical to the earlier ground roll plus rotation.

**Non-standard day.** Constraint altitudes are pressure altitudes; the optional `delta_isa` (K) per
constraint sets `T = T_ISA(h) + delta_isa`, `p = p_ISA(h)`, `rho = p/(R T)`, so theta, sigma and the
speed of sound follow, and the engine lapse (`Propulsion::alpha_atm`) sees the hot-day theta0. It applies
to every altitude-bearing constraint and to the Torenbeek and Loftin overrides. Check: 2000 ft PA, 100 F
gives delta_ISA = 26.7 K, delta = 0.9298, theta = 1.0796, sigma = 0.8613, rho = 0.002047 slug/ft3, all
matching the AAF example (test `hot_day_matches_book_aaf_example`).

**Wing-loading limits:** stall speed and landing roll. `LandingRoll` has two models.
`simple` (default, unchanged): touchdown speed from an average deceleration, `V_stall = V_TD/k_TD`.
`mattingly` (Case 7, Eqs. 2.31 to 2.37): `S_L = S_FR + S_B`, `S_FR = t_FR V_TD` (2.37), `V_TD = k_TD V_stall`,
`S_B = beta (W/S)/(rho g psi_L) ln{1 + psi_L k_TD^2 / (CLmax (mu_B + T_rev/W))}` (2.33) with
`psi_L = CD + CDR + CD_chute - mu_B CL`, CD at CL = 0.8 CLmax/k_TD^2 (the book's estimate). Reverse
thrust is the given ratio `reverse_thrust = (-alpha) T_SL/(beta W_TO)` (so the result stays a pure
wing-loading limit) and the drag chute is `chute_cd` referred to wing area. The quadratic
`a ws + b sqrt(ws) = S_L` is solved for the largest W_TO/S. AAF check (kTD 1.15, tFR 3 s, mu_B 0.18,
beta 0.56, CD_chute 0.5348, 1500 ft, hot day): 70.58 lbf/ft2 with chute (book 70.6), 50.80 without
(book 50.8). Takeoff table: T/W 0.399, 0.798, 1.196, 1.592, 2.005 at W/S 15.5, 46.4, 68.7, 86.9, 103
lbf/ft2 (book 0.4, 0.8, 1.2, 1.6, 2.0).

Not implemented: the approach distance over an obstacle `S_A` (Eq. 2.35, OCR too garbled to verify;
the AAF example omits it), a chute sized in absolute area (needs wing area), and switching the fighter
class preset to the Mattingly landing model (it would change existing results).

**Lapse models (verified against Mattingly Sec. 2.3.2, Eqs. 2.52 to 2.55):** high-bypass,
low-bypass mixed-flow (maximum and military power) and turbojet (maximum and military), each with the
`theta0 <= TR` and `theta0 > TR` branches. All coefficients matched the book for the first three; the
turbojet ones were added from the book and are unit-tested against hand evaluation. Not used: the
book's turboprop thrust model (Eq. 2.56), because propeller aircraft are sized on power loading with
the piston/pressure-ratio power lapse (Gudmundsson form, still **VERIFY** against Raymer/Gudmundsson).

**Weight closure (placeholder, user-calibrated).**

    W0 = W_payload / (1 - f_fuel(W/S) - f_fixed - cw g/(W/S) - (T/W)/(T/W)_engine)

`f_fuel` comes from Breguet cruise and loiter segments with L/D evaluated at the actual wing
loading, which is what couples the mission to the diagram. Because the closed form depends on
`(W/S, T/W)` only, the 3D surface over those axes is cheap to sweep in parallel and the
minimum lies on the constraint envelope. Replace with Raymer/Roskam/Torenbeek component
weights as those chapters are read.

## 2. Torenbeek, *Advanced Aircraft Design* (2013), Chapter 9

Scope is subsonic civil transports, so it complements the military-first plan rather than
replacing it. Relevant for the later commercial (FAR/CS 25) mode:

* Constraints are expressed as minimum installed thrust and wing size: cruise speed with
  initial cruise altitude capability, OEI climb gradients, engine-out altitude capability,
  take-off field length (TOFL), approach speed or landing field length (Sections 9.1, 9.3, 9.5).
* TOFL is the longest of: 1.15 x all-engine take-off distance, continued take-off with one
  engine out, and accelerate-stop (balanced field length) (Section 9.4.1).
* Take-off run `S_RUN = (W/(rho g S CL2))(...)/(2 kT T_V2/W)` with `kT` about 0.85 (Eq. 9.9);
  air distance to a 21 m reference height (Eq. 9.10); total in Eq. 9.11, optimum `CL2` in
  Eq. 9.12 valid for `1.2 < CL2 < 1.8`.
* The primary selection variable for a TOFL constraint is **span loading** `W/b^2`, not wing
  loading, and aspect ratio only enters through the climb-out lift coefficient (Eqs. 9.14 to 9.19).
  This is a good reason for the app to let a constraint be drawn against span loading as an
  alternative x-axis.
* Approximation for minimum thrust for given TOFL: Eqs. 9.19 and 9.20.

Implemented as `Method::Torenbeek`, see section 2b.

## 2b. Method overlays (implemented in `acd_core::methods`)

`Project.method` (TOML `method = "mattingly" | "torenbeek" | "loftin"`, default Mattingly) selects
the formulation used by `solve`. `solve_methods(&project, &[Method])` solves several methods in
parallel (rayon) and returns `(Method, Solution)` pairs with per-constraint curves for overlay.
A method overrides only the constraint kinds its book defines; every other kind falls back to the
Mattingly master equation, so each method gives a complete diagram.

**Mattingly** (unchanged): master equation, Case 5/6 takeoff roll (Eqs. 2.23 to 2.26).

**Torenbeek** (Advanced Aircraft Design 2013, ch. 9, read from the PDF):
* Takeoff (`TakeoffRoll`, `distance` taken as TOFL): Eq. 9.19 with `kD` from Eq. 9.13 solved by
  fixed-point iteration, `W/(b^2 pi E) = (W/S) k1`, `kT = 0.85` (Eq. 9.9 text), `h_TO = 21 m`
  (42 m = `2 h_TO`), `N_eng = 2` (not in the project file; `Params`). Lapse evaluated at `V2`
  with `CL2 = 0.786 CLmax` (Eq. 9.5 text). Eq. 9.20 (simplified) and Eq. 9.7 (second-segment OEI
  climb) exist as tested functions; 9.7 has no constraint kind yet. Mu, rotation time and
  lift-off factor are not used by this method.
* Landing (`LandingRoll`, `distance` taken as the factored LFL): Eq. 9.25 inverted for `V_APP`,
  then Eq. 9.26 `W_L/S <= 0.335 rho V_APP^2 CLmax`, `W_L = beta W_TO`, density at the constraint altitude.
* Propeller aircraft use the master equation for takeoff.

**Loftin / Scholz** (Scholz, Aircraft Design, HAW Hamburg, ch. 5, reproducing Loftin 1980;
statistical jet regressions): landing Eqs. 5.5/5.6 with `kL = 0.107 kg/m^3` (`beta` is
`m_ML/m_MTO`); takeoff Eq. 5.10 with `kTO = 2.34 m^3/kg` (thrust loading directly at sea-level
static, no lapse). Second segment / missed approach Eqs. 5.14, 5.22 to 5.24 are not wired
(no engine-out gradient constraint kind).

**Differences.** Mattingly integrates a physical ground roll with friction and drag; Torenbeek
sizes a combined run plus air distance to 21 m and so depends on span loading and `N_eng`;
Loftin is a pure statistic and ignores drag and aerodynamics other than `CLmax`. Expect the
takeoff curves to differ most. Landing limits differ in the speed model: Mattingly uses constant
deceleration from touchdown speed, Torenbeek includes the air distance and approach speed.

**Not implemented: Raymer (6th ed. ch. 5), Nicolai & Carichner Vol. 1, Roskam Part I.** The Drive
connector refuses downloads over 10 MB and text extraction stops at page 80, so those chapters
could not be read; no coefficients were taken from memory. They can be added as new `Method`
variants once the chapters are available.

## 3a. Layouts and component weight models

Implemented in `crates/acd-core/src/{layout,weights,sizing}.rs`. Project files gain two
additive, defaulted fields; omitting both reproduces the original results exactly.

```toml
layout = "canard"                      # or a [layout] table with kind, lift_system, overrides
[weight_model]                         # default kind = "simple"
kind = "roskam"
class = "transport_jet"
reference_loading = 0.3                # optional: keep T/W and W/S sensitivity
reference_wing_loading = 5500.0
```

**Weight models.** `simple` is the original closure. `raymer` implements Raymer 6th ed.
Table 3.1 (`We/W0 = A W0^C Kvs`; the copy read numbers this chapter 3; metric `A` for kg, composite
0.95, variable sweep 1.04), all 16 classes. `roskam` implements Roskam Part I Eq. (2.16) and
Table 2.15 (`log10 WE = (log10 WTO - A)/B`, lb): twin-engine propeller, business jet, regional
turboprop, transport jet, trainers (piston, turboprop), fighters (jet clean / with external
load), flying boat, supersonic cruise. The twin-engine row reproduces the book's Example 1
(7,900 lb -> about 4,900 lb). `raymer_custom` / `roskam_custom` take user constants. Regressions
do not depend on `W/S` or `T/W`, so optional `reference_*` fields add the wing and engine mass
difference from a reference point. The closure `W0 = Wpay / (1 - f_fuel - f_lift - We/W0(W0))`
is a scalar fixed-point iteration: closed form per surface cell, parallel over the grid.

*Not implemented, with reason:* Raymer's component ("advanced") regressions and Roskam
Part V (the Drive connector text stopped inside Chapter 4 / first pages; PDFs over 10 MB cannot
be downloaded); Roskam Table 2.15 rows for homebuilt, single-engine piston, agricultural and
military patrol/bomb/transport (text layer scrambled, assignment of A/B not reliable). Use the
custom variants with constants from the printed table.

**Layouts.** `LayoutKind` x `LiftSystem`, each a set of explicit deltas on the user's
conventional baseline (`Deltas`: CD0 and K1 factors, CLmax clean/takeoff/landing factors with
trim loss, additive CD0, tail-removed fixed-fraction factor, wing-mass factor, statistical
empty-weight factor) plus a lift-system mass fraction and added constraints. Every delta can be
overridden in the `[layout]` table.

| Item | Value | Provenance |
|---|---|---|
| Flying wing CD0, K1 | x0.41, x1.57 | derived, Torenbeek 2013 Table 5.2 (AWA vs DWB: CL*, (L/D)max; `CD0 = CL*/(2 L/D)`, `K = CD0/CL*^2`), transport class |
| BWB CD0, K1 | x0.47, x1.32 | derived, Torenbeek Table 5.2 (BWB vs DWB) |
| Tandem clean CLmax | x1.055 | Torenbeek Sec. 6.6 (joined wing, trimmed CLmax +4 to 7%) |
| Tandem flap effectiveness | x0.98 | direction from Torenbeek Sec. 6.6; value placeholder |
| Canard K1, CLmax trim loss | x1.05, x0.95 to 0.97 | direction from Torenbeek Sec. 4.3, 6.4.1; values placeholder |
| Hover power loading | `margin sqrt(DL/2rho)/FM` | actuator-disk momentum theory (textbook, not from the library) |
| All tail/structure mass factors | see `LayoutKind::deltas` | placeholder (Torenbeek gives direction only: Sec. 5.1 flying wing, Sec. 6.7 twin-fuselage bending moment at least 50% lower) |
| STOL: CLmax x1.30, +0.004 CD0, 0.02 mass, 300 m rolls | | placeholder |
| VTOL: hover margin 1.2, DL 500 N/m2, FM 0.7, lift units 2000 W/kg, tilt mass 0.06, vectored mass 0.03, added CD0 | | placeholder |

Raymer ch. 4 to 6 and Roskam Part II could not be read in full, so no coefficient was taken
from them. Replace the placeholders as you obtain book or program data.

Constraints added by layouts: STOL adds takeoff-roll and landing-roll constraints at
`stol_distance`; tiltrotor / vectored thrust add a hover floor on the installed loading
(propeller: power loading from momentum theory; jet: thrust-to-weight >= margin); lift + cruise
carries the hover requirement as a lift-unit mass fraction. Use `Project::resolve()` for the
effective aero model and constraint list (reports should call it so they show what was solved).

Examples: `examples/layout_*.toml` (canard, tandem, flying wing, twin boom, BWB transport,
STOL, VTOL tiltrotor, VTOL lift+cruise, V/STOL vectored) and `examples/weights_*.toml`.

## 3. Roadmap and open items

1. Method overlay: Mattingly/Nicolai (done), Raymer, Torenbeek, Gudmundsson, each selectable
   and overlaid on one diagram. Needs the books.
2. Military requirement library (MIL-STD-1797 style flying-qualities and performance cases),
   one aircraft class at a time.
3. Unconventional layouts: first version done (section 3a); replace placeholders with book data.
4. OpenMDAO bridge: ship a bundled Python runtime, run the solver as a child process, and
   exchange the project and results as JSON over stdio. The Rust engine stays the default;
   OpenMDAO is used when gradient-based multi-variable optimization is requested.
3. Unconventional layouts as weight/aero model plug-ins (canard, flying wing, BWB, tandem,
   twin boom, VTOL/STOL), one by one.
4. OpenMDAO bridge (done, v0.1): crate `acd-mdo` runs `python/acd_mdo` as a child process with JSON
   over stdio; Windows releases bundle an embeddable Python with OpenMDAO. Next: mirror each new
   Rust method in `python/acd_mdo/physics.py` (golden parity tests flag drift), add geometry
   design variables (aspect ratio, sweep, t/c) once the aero and weight models depend on them,
   and expose the optimizer as `acd mdo` and in the desktop UI.
4. OpenMDAO bridge (done, v0.1): crate `acd-mdo` runs `python/acd_mdo` as a child process with JSON
   over stdio; Windows releases bundle an embeddable Python with OpenMDAO. Mirror each new
   Rust method in `python/acd_mdo/physics.py` (golden parity tests flag drift).
5. External tools (ASWING, DUST, MBDyn, MYSTRAN, CalculiX): a `Tool` trait that writes input
   decks, runs the executable, and parses results; users point the app at their own installs.
6. Reports: HTML, CSV and JSON exist. PDF and Excel are not implemented yet.
7. Pareto and multi-objective studies; drag-to-pick design point on the 3D surface.
