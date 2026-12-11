//! Data types of the requirements library (the TOML schema).

use crate::quantity::Param;
use serde::Deserialize;
use std::collections::BTreeMap;

/// A registered source document.
#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub title: String,
    /// Document number or ISBN-style identifier, e.g. `MIL-STD-3013`.
    pub number: String,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub date: String,
    /// `public` (distribution A / open) or `book`.
    #[serde(default = "default_kind")]
    pub kind: String,
    /// Where the text was obtained (https URL) or `local:` for a book supplied by the user.
    pub url: String,
    /// Text copy (relative to the specs folder) that `pdf_page` citations index into.
    #[serde(default)]
    pub local_text: Option<String>,
    #[serde(default)]
    pub notes: String,
}
fn default_kind() -> String {
    "public".into()
}

/// A pointer into a source: paragraph, PDF page and a short verbatim quote that proves the value.
#[derive(Clone, Debug, Deserialize)]
pub struct Citation {
    pub doc: String,
    pub para: String,
    #[serde(default)]
    pub pdf_page: u32,
    #[serde(default)]
    pub quote: String,
}

/// How an entry's numbers are backed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// The value is stated in the cited public specification.
    Spec,
    /// The value is stated in the cited textbook.
    Textbook,
    /// Computed or restated from spec values (the citation names the inputs).
    Derived,
    /// Program-defined: a typical default the user must set (the citation shows where the
    /// quantity is defined, not that the number is required).
    Typical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Takeoff,
    Landing,
    Climb,
    Ceiling,
    Maneuver,
    Cruise,
    Loiter,
    Descent,
    Reserves,
    Atmosphere,
    Weights,
    Carrier,
    Friction,
    Fuel,
    Mission,
    Propulsion,
}

/// A rule, definition or ground rule with parameter values.
#[derive(Clone, Debug, Deserialize)]
pub struct Rule {
    pub id: String,
    pub topic: Topic,
    pub title: String,
    pub statement: String,
    /// Class ids this applies to, or `["all"]`.
    #[serde(default = "all")]
    pub classes: Vec<String>,
    pub values: BTreeMap<String, Param>,
    pub basis: Basis,
    pub source: Vec<Citation>,
}
fn all() -> Vec<String> {
    vec!["all".into()]
}

/// One mission segment.
#[derive(Clone, Debug, Deserialize)]
pub struct Segment {
    pub id: String,
    /// warmup_takeoff, climb, cruise, descent, loiter, penetration, combat, withdrawal, refuel,
    /// air_drop, landing, reserves, pattern, maneuver, rendezvous, ground
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub values: BTreeMap<String, Param>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source: Vec<Citation>,
}

/// A mission profile.
#[derive(Clone, Debug, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Aircraft category the profile belongs to in the source (attack, fighter, bomber, ...).
    pub category: String,
    #[serde(default)]
    pub classes: Vec<String>,
    pub summary: String,
    pub basis: Basis,
    pub source: Vec<Citation>,
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub notes: Vec<String>,
}

/// One design requirement (constraint case) in a class set.
#[derive(Clone, Debug, Deserialize)]
pub struct Requirement {
    pub id: String,
    pub category: String,
    pub title: String,
    pub statement: String,
    pub values: BTreeMap<String, Param>,
    pub basis: Basis,
    /// Rules whose definitions this requirement follows.
    #[serde(default)]
    pub rule_refs: Vec<String>,
    pub source: Vec<Citation>,
}

/// The requirement set of one aircraft class.
#[derive(Clone, Debug, Deserialize)]
pub struct ClassSet {
    pub id: String,
    pub label: String,
    pub summary: String,
    #[serde(default)]
    pub profiles: Vec<String>,
    #[serde(default)]
    pub requirement: Vec<Requirement>,
}

/// A typical value quoted from a reference book (never a specification requirement).
#[derive(Clone, Debug, Deserialize)]
pub struct Typical {
    pub id: String,
    pub class: String,
    pub category: String,
    pub title: String,
    pub values: BTreeMap<String, Param>,
    pub basis: Basis,
    pub source: Vec<Citation>,
}
