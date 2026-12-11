# Requirement library and aircraft-class presets

`acd classes` lists the presets, `acd new --class <id> --out project.toml` writes one, and
`acd run project.toml` solves it. The same files live in `examples/class_<id>.toml` (the ids
`uas-tactical` etc. use underscores in file names). Each preset holds (a) performance
constraint cases, (b) a typical mission profile, and (c) starting aero, mass and propulsion
values. Everything is an editable starting point.

## Provenance rules

* A number is labelled **read** only if it comes from book text that was actually read; the file
  comment names the book and table or section.
* Anything else is marked `PLACEHOLDER` in the TOML comment: a typical value, not a requirement
  from any specification.
* No compliance with MIL-F-8785C, MIL-C-5011, FAR 23/25 or any military or airlift
  specification is claimed. The Drive text extraction returned only the first ~80 pages of the
  large PDFs, so Roskam Part VII Appendices A and B (the regulations themselves), Roskam
  Part I Ch. 3 and the sizing chapters of Nicolai and Raymer were not read.

## Sources actually read

| Book | Content used |
|---|---|
| Mattingly, Heiser, Pratt, *Aircraft Engine Design* 2e | Ch. 1 AAF RFP (mission phases 1-14, performance table C.1, pilot 200 lb); Ch. 2 Table 2.E1 and Sec. 2.4.3 (betas, CD0, K1, CLmax, TR, mu, k_TO, k_TD, t_R) |
| Roskam, *Airplane Design* Part I | Table 2.1 (fuel fractions by airplane type), Table 2.2 (L/D and sfc ranges by type) |
| Raymer, *Aircraft Design* 6th ed. | Table 3.2 (historical fractions, matches Roskam fighter values), Table 3.3 (jet SFC), Table 3.4 (propeller cbhp) |
| Nicolai and Carichner, *Fundamentals of Aircraft and Airship Design* Vol. 1 | Table 1.2 (UAV classes), Table 1.4 (military specification titles, not content) |
| Roskam Part VII | Ch. 2 text on maneuvering flight (instantaneous vs sustained load factors, "no sustained maneuvering requirements in FAR 25"); the appendices were not readable |

## Classes

| id | Class | Propulsion model | Constraints | Mission | Basis |
|---|---|---|---|---|---|
| `fighter` | Fighter / attack | low-bypass max, TR 1.07 | takeoff, landing, supercruise M1.5/30 kft, Mach 1.8/40 kft, 5 g turns at M1.6 and M0.9, acceleration 0.8-1.6 M in 50 s | AAF phases 1-14 | Constraints and aero from Mattingly; fractions Roskam; SFC Raymer; payload and combat fuel placeholders |
| `trainer` | Jet trainer | turbojet max lapse | takeoff, landing, stall, max speed, 3 g turn, Ps, climb, ceiling | transit, training, return | Fractions Roskam, SFC Raymer; all requirements placeholders |
| `transport` | Transport / tanker / cargo | high-bypass | takeoff, landing, stall, cruise, top of climb, initial climb | cruise plus reserve | same |
| `bomber` | Bomber / strike | high-bypass | takeoff, landing, stall, high-altitude cruise, low-level dash, turn, ceiling | hi-lo-hi | same |
| `patrol` | Maritime patrol / ASW | turboprop | takeoff, landing, stall, cruise, low-level turn, climb, ceiling | transit, loiter, return | Fractions Roskam, cbhp Raymer |
| `uas-tactical` | Tactical UAS | piston | takeoff, landing, stall, cruise, dash, climb, ceiling | transit, 8 h loiter | Class definition Nicolai, cbhp Raymer |
| `uas-male` | MALE UAS | turboprop | same set | 24 h loiter | same |
| `uas-hale` | HALE UAS | high-bypass | same set, 60 kft cruise | 20 h loiter | Class definition Nicolai, SFC Raymer |
| `light` | Light / utility | piston | takeoff, landing, stall, cruise, climb, ceiling | cruise plus reserve | Fractions and L/D Roskam, cbhp Raymer |

Propeller classes give mission `sfc` as the equivalent value `c = cbhp V / (550 eta_p)`
(derivation in each file's comments), because the mission model uses a thrust-style sfc.

## Fighter modelling notes

The engine has one parabolic polar. Mattingly's AAF polar changes with Mach (CD0 0.014 / K1
0.18 subsonic, CD0 0.028 / K1 0.27-0.32 supersonic), so the supersonic constraints carry the
increase as `cdr`; the `cdr` for the 1.6 M turn includes the K1 change evaluated near
W/S = 64 psf. The 100 F day at 2000 ft PA is not modelled (ISA only), "no afterburner" supercruise
is not selectable, and the landing case uses average braking deceleration (mu_B = 0.18) without
the 3 s free roll or drag chute.

## Known gaps (need engine changes owned elsewhere)

* One-engine-out climb gradients (an engine-count field is needed).
* Per-constraint polars (supersonic CD0 and K1) and per-constraint throttle setting.
* Hot-day takeoff and landing.

## API

`acd_core::library`: `AircraftClass` (`ALL`, `id`, `label`, `from_id`), `classes()`,
`template(class) -> Template { class, summary, project, sources }`, `Params { name, payload_kg,
range_m, takeoff_m, landing_m }` (`Params::parse` accepts strings such as `"1500 ft"`),
`instantiate(class, &Params) -> Result<Project, LibraryError>`, `instantiate_by_id`,
`template_toml(class)` and `to_toml(class, &Params)`.
`range` scales all cruise legs so they sum to the requested range; `takeoff` and `landing`
replace every takeoff-roll and landing-roll distance.

## Sourced military rules

The sourced MIL-STD-3013 rules, mission profiles and per-class requirement sets are in
`data/requirements/` (crate `acd-requirements`); see [military-requirements.md](military-requirements.md).
