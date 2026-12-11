//! Requirement library and aircraft-class presets.
//!
//! Each [`AircraftClass`] has a [`Template`]: a complete [`Project`] (constraint cases, a typical
//! mission profile and starting aero / mass / propulsion values) plus a list of [`SourceNote`]s
//! that say where each group of numbers came from. Every note is either [`Basis::Read`] (a value
//! taken from text of a book that was actually read, with book and table/section) or
//! [`Basis::Placeholder`] (a typical starting value for the user to edit; not a requirement taken
//! from any specification). The library never claims compliance with a specification.
//!
//! The templates are the commented TOML files under `examples/class_*.toml`, embedded at
//! compile time, so the files users open and the presets the code instantiates are the same.

use crate::constraints::ConstraintKind;
use crate::mission::Segment;
use crate::project::{Project, ProjectError};
use crate::units::{parse_quantity, Dim, Qty};

/// Aircraft classes with a preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AircraftClass {
    /// Fighter / attack (Mattingly AAF based).
    Fighter,
    /// Military jet trainer.
    Trainer,
    /// Transport / tanker / cargo (jet).
    Transport,
    /// Bomber / strike.
    Bomber,
    /// Maritime patrol / ASW (turboprop).
    Patrol,
    /// Tactical UAS (piston).
    UasTactical,
    /// MALE UAS (turboprop).
    UasMale,
    /// HALE UAS (turbofan).
    UasHale,
    /// Light aircraft / utility (piston).
    Light,
}

impl AircraftClass {
    pub const ALL: [AircraftClass; 9] = [
        AircraftClass::Fighter,
        AircraftClass::Trainer,
        AircraftClass::Transport,
        AircraftClass::Bomber,
        AircraftClass::Patrol,
        AircraftClass::UasTactical,
        AircraftClass::UasMale,
        AircraftClass::UasHale,
        AircraftClass::Light,
    ];

    /// Short identifier used on the command line (`acd new --class <id>`).
    pub fn id(self) -> &'static str {
        match self {
            AircraftClass::Fighter => "fighter",
            AircraftClass::Trainer => "trainer",
            AircraftClass::Transport => "transport",
            AircraftClass::Bomber => "bomber",
            AircraftClass::Patrol => "patrol",
            AircraftClass::UasTactical => "uas-tactical",
            AircraftClass::UasMale => "uas-male",
            AircraftClass::UasHale => "uas-hale",
            AircraftClass::Light => "light",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AircraftClass::Fighter => "Fighter / attack",
            AircraftClass::Trainer => "Military jet trainer",
            AircraftClass::Transport => "Transport / tanker / cargo",
            AircraftClass::Bomber => "Bomber / strike",
            AircraftClass::Patrol => "Maritime patrol / ASW",
            AircraftClass::UasTactical => "UAS, tactical",
            AircraftClass::UasMale => "UAS, MALE",
            AircraftClass::UasHale => "UAS, HALE",
            AircraftClass::Light => "Light aircraft / utility",
        }
    }

    /// Parse an identifier (case-insensitive; `_` and `-` are interchangeable).
    pub fn from_id(s: &str) -> Option<AircraftClass> {
        let s = s.trim().to_ascii_lowercase().replace('_', "-");
        AircraftClass::ALL.into_iter().find(|c| c.id() == s)
    }

    fn toml(self) -> &'static str {
        match self {
            AircraftClass::Fighter => include_str!("../../../examples/class_fighter.toml"),
            AircraftClass::Trainer => include_str!("../../../examples/class_trainer.toml"),
            AircraftClass::Transport => include_str!("../../../examples/class_transport.toml"),
            AircraftClass::Bomber => include_str!("../../../examples/class_bomber.toml"),
            AircraftClass::Patrol => include_str!("../../../examples/class_patrol.toml"),
            AircraftClass::UasTactical => include_str!("../../../examples/class_uas_tactical.toml"),
            AircraftClass::UasMale => include_str!("../../../examples/class_uas_male.toml"),
            AircraftClass::UasHale => include_str!("../../../examples/class_uas_hale.toml"),
            AircraftClass::Light => include_str!("../../../examples/class_light.toml"),
        }
    }
}

/// How trustworthy a group of numbers is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// Taken from book text that was read; `reference` names the book and table or section.
    Read,
    /// Typical starting value, not from a specification. Edit it.
    Placeholder,
}

/// Provenance of one group of template values.
#[derive(Clone, Copy, Debug)]
pub struct SourceNote {
    pub item: &'static str,
    pub reference: &'static str,
    pub basis: Basis,
}

const fn read(item: &'static str, reference: &'static str) -> SourceNote {
    SourceNote {
        item,
        reference,
        basis: Basis::Read,
    }
}
const fn placeholder(item: &'static str, reference: &'static str) -> SourceNote {
    SourceNote {
        item,
        reference,
        basis: Basis::Placeholder,
    }
}

const ROSKAM_T21: &str = "Roskam, Airplane Design Part I, Table 2.1";
const RAYMER_T33: &str = "Raymer, Aircraft Design 6th ed., Table 3.3";
const RAYMER_T34: &str = "Raymer, Aircraft Design 6th ed., Table 3.4";
const NICOLAI_T12: &str =
    "Nicolai & Carichner, Fundamentals of Aircraft and Airship Design Vol.1, Table 1.2";

/// A class preset: the project plus its provenance notes.
#[derive(Clone, Debug)]
pub struct Template {
    pub class: AircraftClass,
    pub summary: &'static str,
    pub project: Project,
    pub sources: Vec<SourceNote>,
}

/// User parameters applied on top of a template. All values are SI; `None` keeps the template value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params {
    pub name: Option<String>,
    /// Payload plus crew (kg).
    pub payload_kg: Option<f64>,
    /// Total cruise range (m): the template's cruise legs are scaled proportionally to sum to this.
    pub range_m: Option<f64>,
    /// Takeoff distance (m): applied to every takeoff-roll constraint.
    pub takeoff_m: Option<f64>,
    /// Landing distance (m): applied to every landing-roll constraint.
    pub landing_m: Option<f64>,
}

impl Params {
    /// Build from optional strings with units, e.g. `"1800 kg"`, `"400 nmi"`, `"1500 ft"`.
    pub fn parse(
        payload: Option<&str>,
        range: Option<&str>,
        takeoff: Option<&str>,
        landing: Option<&str>,
    ) -> Result<Params, LibraryError> {
        let q = |s: Option<&str>, d: Dim| -> Result<Option<f64>, LibraryError> {
            s.map(|s| parse_quantity(s, d).map_err(|e| LibraryError::Invalid(e.to_string())))
                .transpose()
        };
        Ok(Params {
            name: None,
            payload_kg: q(payload, Dim::Mass)?,
            range_m: q(range, Dim::Length)?,
            takeoff_m: q(takeoff, Dim::Length)?,
            landing_m: q(landing, Dim::Length)?,
        })
    }

    fn is_empty(&self) -> bool {
        *self == Params::default()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("unknown aircraft class '{0}' (run `acd classes` for the list)")]
    UnknownClass(String),
    #[error("invalid parameter: {0}")]
    Invalid(String),
    #[error(transparent)]
    Project(#[from] ProjectError),
}

/// All classes, in display order.
pub fn classes() -> &'static [AircraftClass] {
    &AircraftClass::ALL
}

/// The preset for a class, with default parameters.
pub fn template(class: AircraftClass) -> Template {
    let project = Project::from_toml(class.toml()).expect("bundled class template must parse");
    let (summary, sources) = notes(class);
    Template {
        class,
        summary,
        project,
        sources,
    }
}

/// Raw commented TOML text of the preset (the same text as `examples/class_<id>.toml`).
pub fn template_toml(class: AircraftClass) -> &'static str {
    class.toml()
}

/// Instantiate a validated [`Project`] from a class and user parameters.
pub fn instantiate(class: AircraftClass, params: &Params) -> Result<Project, LibraryError> {
    let mut p = template(class).project;
    for (v, what) in [
        (params.payload_kg, "payload"),
        (params.range_m, "range"),
        (params.takeoff_m, "takeoff distance"),
        (params.landing_m, "landing distance"),
    ] {
        if let Some(v) = v {
            if !(v.is_finite() && v > 0.0) {
                return Err(LibraryError::Invalid(format!("{what} must be positive")));
            }
        }
    }
    if let Some(n) = &params.name {
        p.name = n.clone();
    }
    if let Some(m) = params.payload_kg {
        p.masses.payload = Qty(m);
    }
    if let Some(r) = params.range_m {
        let total: f64 = p
            .mission
            .iter()
            .filter_map(|s| {
                if let Segment::Cruise { range, .. } = s {
                    Some(range.0)
                } else {
                    None
                }
            })
            .sum();
        if total <= 0.0 {
            return Err(LibraryError::Invalid(
                "this class has no cruise segment to scale".into(),
            ));
        }
        for s in &mut p.mission {
            if let Segment::Cruise { range, .. } = s {
                range.0 *= r / total;
            }
        }
    }
    for c in &mut p.constraints {
        match &mut c.kind {
            ConstraintKind::TakeoffRoll { distance, .. } => {
                if let Some(d) = params.takeoff_m {
                    distance.0 = d;
                    c.name = format!("Takeoff distance {d:.0} m");
                }
            }
            ConstraintKind::LandingRoll { distance, .. } => {
                if let Some(d) = params.landing_m {
                    distance.0 = d;
                    c.name = format!("Landing distance {d:.0} m");
                }
            }
            _ => {}
        }
    }
    p.validate()?;
    Ok(p)
}

/// Instantiate by class identifier.
pub fn instantiate_by_id(id: &str, params: &Params) -> Result<Project, LibraryError> {
    let class =
        AircraftClass::from_id(id).ok_or_else(|| LibraryError::UnknownClass(id.to_string()))?;
    instantiate(class, params)
}

/// Project file text for `acd new`. With default parameters this is the commented template
/// verbatim; otherwise the instantiated project serialised (SI numbers) under a provenance header.
pub fn to_toml(class: AircraftClass, params: &Params) -> Result<String, LibraryError> {
    if params.is_empty() {
        return Ok(class.toml().to_string());
    }
    let p = instantiate(class, params)?;
    let mut out = format!(
        "# Generated from the '{}' class preset with user parameters; values are SI.\n\
         # Source notes (see docs/requirements-library.md and examples/class_{}.toml for line-by-line comments):\n",
        class.id(),
        class.id().replace('-', "_")
    );
    for n in template(class).sources {
        let tag = if n.basis == Basis::Read {
            "read"
        } else {
            "PLACEHOLDER"
        };
        out.push_str(&format!("#   [{tag}] {}: {}\n", n.item, n.reference));
    }
    out.push('\n');
    out.push_str(&toml::to_string(&p).map_err(|e| LibraryError::Invalid(e.to_string()))?);
    Ok(out)
}

fn notes(class: AircraftClass) -> (&'static str, Vec<SourceNote>) {
    match class {
        AircraftClass::Fighter => (
            "Air-to-Air Fighter: takeoff, landing, supercruise, Mach 1.8, 5 g turns, acceleration; hi-lo-hi style combat mission.",
            vec![
                read("Requirements, betas, CD0/K1, CLmax, TR", "Mattingly, Heiser & Pratt, Aircraft Engine Design 2e, Ch.1 RFP and Table 2.E1 / Sec. 2.4.3"),
                read("Warm-up/takeoff/landing fuel fractions", "Roskam, Airplane Design Part I, Table 2.1 (fighters)"),
                read("Turbofan SFC", RAYMER_T33),
                placeholder("Payload, mass fractions, combat/supersonic leg fuel", "typical starting values"),
            ],
        ),
        AircraftClass::Trainer => (
            "Jet trainer: field performance, stall, maximum speed, moderate turn and Ps, ceiling.",
            vec![
                read("Trainer fuel fractions", "Roskam Part I Table 2.1 (military trainers)"),
                read("Turbofan SFC", RAYMER_T33),
                placeholder("All performance requirements, aero, masses, mission legs", "no trainer specification was read"),
            ],
        ),
        AircraftClass::Transport => (
            "Jet transport / tanker / cargo: long cruise, field length, top-of-climb. One-engine-out not modelled.",
            vec![
                read("Transport fuel fractions", "Roskam Part I Table 2.1 (transport jets)"),
                read("High-bypass SFC", RAYMER_T33),
                placeholder("All requirements, aero, masses, range", "no airlift specification or FAR 25 text was read"),
            ],
        ),
        AircraftClass::Bomber => (
            "Bomber / strike: hi-lo-hi style mission with low-level dash.",
            vec![
                read("Patrol/bomb/transport fuel fractions", "Roskam Part I Table 2.1"),
                read("High-bypass SFC", RAYMER_T33),
                placeholder("Mission legs, requirements, aero, masses", "no bomber specification was read"),
            ],
        ),
        AircraftClass::Patrol => (
            "Maritime patrol / ASW turboprop: transit, long on-station loiter, low-level search.",
            vec![
                read("Patrol fuel fractions, L/D ranges", "Roskam Part I Tables 2.1 and 2.2"),
                read("Turboprop cbhp", RAYMER_T34),
                placeholder("Mission legs, requirements, aero, masses", "no patrol specification was read"),
            ],
        ),
        AircraftClass::UasTactical => (
            "Tactical UAS, piston propeller: long loiter, short field.",
            vec![
                read("UAV class definitions", NICOLAI_T12),
                read("Piston cbhp, propeller efficiency", RAYMER_T34),
                read("Single-engine fuel fractions", ROSKAM_T21),
                placeholder("Everything else", "no UAS requirement document was read"),
            ],
        ),
        AircraftClass::UasMale => (
            "MALE UAS, turboprop: 24 h loiter at medium altitude.",
            vec![
                read("UAV class definitions", NICOLAI_T12),
                read("Turboprop cbhp, propeller efficiency", RAYMER_T34),
                read("Turboprop fuel fractions (regional TBP row)", ROSKAM_T21),
                placeholder("Everything else", "no MALE requirement document was read"),
            ],
        ),
        AircraftClass::UasHale => (
            "HALE UAS, high-bypass turbofan: very high altitude, 20 h loiter.",
            vec![
                read("UAV class definitions", NICOLAI_T12),
                read("High-bypass SFC", RAYMER_T33),
                read("Fuel fractions (business-jet row)", ROSKAM_T21),
                placeholder("Everything else", "no HALE requirement document was read"),
            ],
        ),
        AircraftClass::Light => (
            "Light utility, single piston engine: field length, stall, cruise, climb, ceiling.",
            vec![
                read("Single-engine fuel fractions and L/D", "Roskam Part I Tables 2.1 and 2.2"),
                read("Piston cbhp, propeller efficiency", RAYMER_T34),
                placeholder("Requirements, aero, masses", "FAR 23 text was not read; no compliance is claimed"),
            ],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solve::solve;

    #[test]
    fn every_class_instantiates_validates_and_solves() {
        for &c in classes() {
            let p =
                instantiate(c, &Params::default()).unwrap_or_else(|e| panic!("{}: {e}", c.id()));
            p.validate().unwrap();
            let s = solve(&p);
            let d = s
                .design
                .unwrap_or_else(|| panic!("{} has no feasible design", c.id()));
            assert!(
                d.objective > 0.0 && d.ws > 0.0 && d.loading > 0.0,
                "{}",
                c.id()
            );
            assert!(d.sized.fuel > 0.0, "{}", c.id());
        }
    }

    #[test]
    fn every_class_has_the_standard_constraint_kinds_and_labels() {
        for &c in classes() {
            let t = template(c);
            let has =
                |f: fn(&ConstraintKind) -> bool| t.project.constraints.iter().any(|x| f(&x.kind));
            assert!(
                has(|k| matches!(k, ConstraintKind::TakeoffRoll { .. })),
                "{} takeoff",
                c.id()
            );
            assert!(
                has(|k| matches!(k, ConstraintKind::LandingRoll { .. })),
                "{} landing",
                c.id()
            );
            assert!(
                has(|k| matches!(k, ConstraintKind::Cruise { .. })),
                "{} cruise",
                c.id()
            );
            assert!(
                t.sources.iter().any(|n| n.basis == Basis::Read),
                "{} sources",
                c.id()
            );
            assert!(
                c.toml().contains("PLACEHOLDER"),
                "{} must label placeholders",
                c.id()
            );
            assert!(!t.project.mission.is_empty());
        }
    }

    #[test]
    fn ids_round_trip_and_are_unique() {
        for &c in classes() {
            assert_eq!(AircraftClass::from_id(c.id()), Some(c));
        }
        assert_eq!(
            AircraftClass::from_id("UAS_Male"),
            Some(AircraftClass::UasMale)
        );
        assert_eq!(AircraftClass::from_id("nope"), None);
        let mut ids: Vec<_> = classes().iter().map(|c| c.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), classes().len());
    }

    #[test]
    fn parameters_are_applied() {
        let base = instantiate(AircraftClass::Fighter, &Params::default()).unwrap();
        let prm = Params::parse(
            Some("3000 kg"),
            Some("600 nmi"),
            Some("2000 ft"),
            Some("1800 ft"),
        )
        .unwrap();
        let p = instantiate(AircraftClass::Fighter, &prm).unwrap();
        assert!((p.masses.payload.0 - 3000.0).abs() < 1e-9);
        let cruise: f64 = p
            .mission
            .iter()
            .filter_map(|s| {
                if let Segment::Cruise { range, .. } = s {
                    Some(range.0)
                } else {
                    None
                }
            })
            .sum();
        assert!((cruise - 600.0 * 1852.0).abs() < 1e-6);
        let roll = p.constraints.iter().find_map(|c| match &c.kind {
            ConstraintKind::TakeoffRoll { distance, .. } => Some(distance.0),
            _ => None,
        });
        assert!((roll.unwrap() - 2000.0 * 0.3048).abs() < 1e-9);
        let w = |p: &Project| solve(p).design.unwrap().objective;
        assert!(w(&p) > w(&base));
        assert!(instantiate(
            AircraftClass::Fighter,
            &Params {
                payload_kg: Some(-1.0),
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn generated_toml_round_trips() {
        for &c in classes() {
            let prm = Params {
                payload_kg: Some(c_payload(c) * 1.1),
                ..Default::default()
            };
            let text = to_toml(c, &prm).unwrap();
            let p = Project::from_toml(&text).unwrap_or_else(|e| panic!("{}: {e}", c.id()));
            assert!(solve(&p).design.is_some(), "{}", c.id());
            assert!(Project::from_toml(&to_toml(c, &Params::default()).unwrap()).is_ok());
        }
    }

    fn c_payload(c: AircraftClass) -> f64 {
        template(c).project.masses.payload.0
    }
}
