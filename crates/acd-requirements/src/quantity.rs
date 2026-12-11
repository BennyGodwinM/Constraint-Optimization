//! Parsing of quantities with units ("50 ft", "0.5 %", "20 min").

use serde::{Deserialize, Deserializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Length,
    Speed,
    Time,
    Angle,
    AngleRate,
    Accel,
    Mass,
    Force,
    Density,
    EnergyPerMass,
    Temperature,
    Ratio,
    Count,
    Pressure,
    FuelRate,
    Dimensionless,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub value: f64,
    pub unit: String,
    pub dim: Dim,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum QuantityError {
    #[error("'{0}' is not a number followed by a known unit")]
    Syntax(String),
    #[error("unknown unit '{0}'")]
    Unit(String),
}

/// (unit, dimension, factor to SI base). Temperatures (degF, degC, K) are handled in `si`.
const UNITS: &[(&str, Dim, f64)] = &[
    ("m", Dim::Length, 1.0),
    ("km", Dim::Length, 1000.0),
    ("ft", Dim::Length, 0.3048),
    ("in", Dim::Length, 0.0254),
    ("nmi", Dim::Length, 1852.0),
    ("m/s", Dim::Speed, 1.0),
    ("ft/s", Dim::Speed, 0.3048),
    ("ft/min", Dim::Speed, 0.3048 / 60.0),
    ("kn", Dim::Speed, 1852.0 / 3600.0),
    ("ktas", Dim::Speed, 1852.0 / 3600.0),
    ("kcas", Dim::Speed, 1852.0 / 3600.0),
    ("s", Dim::Time, 1.0),
    ("min", Dim::Time, 60.0),
    ("h", Dim::Time, 3600.0),
    ("deg", Dim::Angle, std::f64::consts::PI / 180.0),
    ("deg/s", Dim::AngleRate, std::f64::consts::PI / 180.0),
    ("g", Dim::Accel, 9.80665),
    ("kn/s", Dim::Accel, 1852.0 / 3600.0),
    ("ft/s2", Dim::Accel, 0.3048),
    ("lb", Dim::Mass, 0.45359237),
    ("kg", Dim::Mass, 1.0),
    ("lb/gal", Dim::Density, 0.45359237 / 0.003785411784),
    ("BTU/lb", Dim::EnergyPerMass, 2326.0),
    ("%", Dim::Ratio, 0.01),
    ("psf", Dim::Pressure, 47.88025898),
    ("1/h", Dim::FuelRate, 1.0 / 3600.0),
    ("mach", Dim::Dimensionless, 1.0),
    ("ratio", Dim::Dimensionless, 1.0),
    ("count", Dim::Count, 1.0),
    ("degF", Dim::Temperature, 1.0),
    ("degC", Dim::Temperature, 1.0),
    ("K", Dim::Temperature, 1.0),
];

impl Quantity {
    pub fn parse(s: &str) -> Result<Quantity, QuantityError> {
        let s = s.trim();
        let split = s
            .find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E' | ',')))
            .unwrap_or(s.len());
        // An 'e' that starts a unit is not an exponent: back off if the number part does not parse.
        let (mut num, mut unit) = (&s[..split], s[split..].trim());
        if num.parse::<f64>().is_err() {
            let digits_end = s
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | ',')))
                .unwrap_or(s.len());
            num = &s[..digits_end];
            unit = s[digits_end..].trim();
        }
        let cleaned: String = num.chars().filter(|c| *c != ',').collect();
        let value: f64 = cleaned
            .parse()
            .map_err(|_| QuantityError::Syntax(s.to_string()))?;
        if unit.is_empty() {
            return Err(QuantityError::Syntax(s.to_string()));
        }
        let (_, dim, _) = UNITS
            .iter()
            .find(|(u, _, _)| *u == unit)
            .ok_or_else(|| QuantityError::Unit(unit.to_string()))?;
        Ok(Quantity {
            value,
            unit: unit.to_string(),
            dim: *dim,
        })
    }

    /// Value in SI base units (m, m/s, s, rad, m/s2, kg, kg/m3, J/kg, ratio, Pa, 1/s, K).
    pub fn si(&self) -> f64 {
        match self.unit.as_str() {
            "degF" => (self.value - 32.0) * 5.0 / 9.0 + 273.15,
            "degC" => self.value + 273.15,
            "K" => self.value,
            u => {
                self.value
                    * UNITS
                        .iter()
                        .find(|(n, _, _)| *n == u)
                        .map(|x| x.2)
                        .unwrap_or(1.0)
            }
        }
    }
}

/// A parameter value: a bare number, a quantity with a unit, or free text.
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Num(f64),
    Qty(Quantity),
    Text(String),
}

impl Param {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Param::Num(v) => Some(*v),
            Param::Qty(q) => Some(q.value),
            Param::Text(_) => None,
        }
    }
    pub fn si(&self) -> Option<f64> {
        match self {
            Param::Num(v) => Some(*v),
            Param::Qty(q) => Some(q.si()),
            Param::Text(_) => None,
        }
    }
}

impl<'de> Deserialize<'de> for Param {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Param, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            F(f64),
            I(i64),
            S(String),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::F(v) => Param::Num(v),
            Raw::I(v) => Param::Num(v as f64),
            Raw::S(s) => {
                // "text:" forces free text; otherwise a leading digit must parse as a quantity.
                if let Some(t) = s.strip_prefix("text:") {
                    Param::Text(t.trim().to_string())
                } else if s
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+')
                {
                    Param::Qty(Quantity::parse(&s).map_err(serde::de::Error::custom)?)
                } else {
                    Param::Text(s)
                }
            }
        })
    }
}
