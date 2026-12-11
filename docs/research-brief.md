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
example uses M = 0.1). The obstacle-clearance case (Eqs. 2.27 to 2.30) is not implemented yet.

**Wing-loading limits:** stall speed and landing roll (touchdown speed from average
deceleration, `V_stall = V_TD/1.15`).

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

Planned: `Method::Torenbeek` for takeoff and OEI constraints, once equations are
transcribed and checked page by page.

## 3. Roadmap and open items

1. Method overlay: Mattingly/Nicolai (done), Raymer, Torenbeek, Gudmundsson, each selectable
   and overlaid on one diagram. Needs the books.
2. Military requirement library (MIL-STD-1797 style flying-qualities and performance cases),
   one aircraft class at a time.
3. Unconventional layouts as weight/aero model plug-ins (canard, flying wing, BWB, tandem,
   twin boom, VTOL/STOL), one by one.
4. OpenMDAO bridge (done, v0.1): crate `acd-mdo` runs `python/acd_mdo` as a child process with JSON
   over stdio; Windows releases bundle an embeddable Python with OpenMDAO. Next: mirror each new
   Rust method in `python/acd_mdo/physics.py` (golden parity tests flag drift), add geometry
   design variables (aspect ratio, sweep, t/c) once the aero and weight models depend on them,
   and expose the optimizer as `acd mdo` and in the desktop UI.
5. External tools (ASWING, DUST, MBDyn, MYSTRAN, CalculiX): a `Tool` trait that writes input
   decks, runs the executable, and parses results; users point the app at their own installs.
6. Reports: HTML, CSV and JSON exist. PDF and Excel are not implemented yet.
7. Pareto and multi-objective studies; drag-to-pick design point on the 3D surface.
