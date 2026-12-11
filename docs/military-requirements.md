# Military requirements library

`crates/acd-requirements` plus `data/requirements/` hold the military design-requirement rules the app
uses for sizing and constraint analysis. Everything is versioned TOML data with a source citation per
entry. Scope is design only (sizing, constraint analysis, mission rules). Flight dynamics, stability and
handling-quality requirements are not part of it.

## Sources

| id | Document | Status |
|---|---|---|
| `mil-std-3013` | MIL-STD-3013 (14 Feb 2003), Glossary of Definitions, Ground Rules, and Mission Profiles to Define Air Vehicle Performance Capability. Distribution A. | Read in full; every rule and profile cites it. Revisions A and B were not available from a public mirror, so re-check against 3013B. |
| `jssg-2001b` | JSSG-2001B Air Vehicle | Unit weights only. For fixed-wing point performance the guide defers to MIL-STD-3013 and the program CDD. |
| `mil-c-5011b` | MIL-C-005011B | Registered, not cited: the public copy is a poor scan, and MIL-STD-3013 restates its hot-day atmosphere. |

Text copies (`pdftotext -layout`, with `=== [PDF PAGE n] ===` markers) are in the project files folder
under `aircraft-app/books/specs/`; the `pdf_page` of every citation indexes into them. URLs are in
`data/requirements/sources.toml`.

## What is in it

* `rules/` (40+ rules): takeoff (liftoff and obstacle speeds, 50 ft obstacle, ground-run conditions,
  critical field length, warm-up fuel), friction (default and per runway condition), landing (approach,
  touchdown, carrier approach, waveoff, vertical landing), climb and ceilings (absolute 0, service
  100 ft/min, cruise 300, combat 500), maneuver (sustained and instantaneous load factor, combat fuel,
  ordnance rules), cruise, loiter, descent, reserves (land, carrier, STOVL), refuel times, standard,
  hot, tropical and polar atmospheres, fuel properties, unit weights, thrust settings, catapult and deck
  launch criteria.
* `profiles/appendix-b-missions.toml`: all 40 Appendix B mission profiles as segment tables
  (CAS, interdiction variants, SUCAP, SEAD, bomber, transport, AWACS, electronics, CAP, intercepts, sweeps,
  reconnaissance, tankers, trainers, FAC, ASW, minelaying, ferry).
* `classes/classes.toml`: per class (fighter, trainer, transport, bomber, patrol, uas-tactical, uas-male,
  uas-hale) the requirement cases that follow from the rules, each with `rule_refs`, the profiles that
  apply, and `basis`.

* `typical/textbook-typical-values.toml`: 105 typical values quoted verbatim from Raymer (Tables 5.1, 5.3,
  5.5, 14.2, F.2, F.5), Roskam Part I (Tables 3.1, 3.7, 3.8 and the example specs of 2.18 and 2.19),
  Mattingly (AAF RFP and Table 2.E1) and Nicolai (Tables 6.1, 6.2, 18.1), by class (`Library::typical_for`).
  `basis = "textbook"`: these are typical or worked-example values, not specification requirements. UAS
  tactical and MALE have none, because none of the four books tabulates them. Garbled tables (Roskam
  Table 3.3) were skipped and Roskam Tables 3.1 and 3.7 have unit caveats noted in the research file
  `aircraft-app/requirements-research/textbook-typical-values.toml`.

## Schema (version 1)

Every file starts with `schema = 1` and holds `[[source]]`, `[[rule]]`, `[[profile]]`, `[[class]]` or `[[typical]]`
tables. Quantities are strings with units (`"50 ft"`, `"2.5 %"`, `"102.92 degF"`, `"20 min"`); a string
that starts with a digit but is not a quantity must be prefixed `text:`. A citation is
`{ doc, para, pdf_page, quote }` where `quote` is a short verbatim string found on that PDF page.
`basis` is `spec` (value stated in the cited paragraph), `textbook`, `derived` or `typical`.

Validation (`Library::validate`, run at load) rejects duplicate ids, unknown source, class, profile and
rule references, citations without a paragraph, page or quote, rules without values, and an unreadable
quantity.

## Using it

```rust
let lib = acd_requirements::Library::bundled()?;          // compiled in
let lib = acd_requirements::Library::from_dir(path)?;      // user copy, for tinkering
let rule = lib.rule("ceiling.service").unwrap();
let roc_si = rule.values["rate_of_climb"].si().unwrap();   // m/s
```

## Constraint cases for the solver

`Library::constraints_for(class, &Program)` emits `[[constraints]]` TOML from a class's requirement set.
The specification supplies the defining numbers (50 ft obstacle, 1.10 Vs liftoff, hot-day ISA + 24.4 K,
Ps of 1.6667 / 5.0 / 8.3333 ft/s at the service / cruise / combat ceilings, braking friction 0.30 or
0.38) and `Program` supplies the magnitudes (distances, altitudes, Mach, load factor). A case is emitted
only when the class has the requirement and the program gave its magnitude. Tests parse the output with
`acd-core` and swap it into a bundled class project. The solver has no per-constraint throttle setting
or one-engine-out case yet, so those definitions are noted but not emitted.

## Maintaining citations

`python3 -I tools/requirements/cite.py` fills `pdf_page` for new citations (write `pdf_page = 0`) and
`--check` verifies every quote against the spec text. The Rust test
`citations_are_verifiable_against_the_spec_text` does the same when the text copies exist
(`ACD_SPECS_DIR`, default `/mnt/project-files/aircraft-app/books/specs`) and is skipped otherwise.

## Program-defined values

MIL-STD-3013 defines how to calculate performance, not how much a given aircraft must achieve. Those
magnitudes (takeoff distance, ceiling altitude, sustained g) come from the program requirements
document, so they appear as `text: program-defined`. The typical numbers used by the class presets
(`docs/requirements-library.md`) stay where they are; a later change cross-references them.
