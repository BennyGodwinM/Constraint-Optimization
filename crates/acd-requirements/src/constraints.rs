//! Emit `[[constraints]]` TOML for the constraint solver from a class's requirement set.
//!
//! The specification fixes the *definition* of each case (50 ft obstacle, 1.10 Vs liftoff, rate of
//! climb of 100/300/500 ft/min at the ceilings, braking friction, hot-day temperature). The program
//! supplies the magnitudes (distances, altitudes, Mach numbers) in [`Program`]. A case is emitted
//! only when the class has the matching requirement and the program gave its magnitude. The output
//! is plain text, so this module has no dependency on the solver crate.

use crate::{Library, Param};
use std::fmt::Write;

/// An altitude and Mach pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub altitude_ft: f64,
    pub mach: f64,
}

/// Program-defined magnitudes. Everything is optional.
#[derive(Clone, Debug, Default)]
pub struct Program {
    /// Total takeoff distance over a 50 ft obstacle (ft) and field elevation (ft).
    pub takeoff_distance_ft: Option<f64>,
    pub field_elevation_ft: f64,
    /// Also emit the hot-day case (ISA + 24.4 K from the hot-day ground atmosphere).
    pub hot_day: bool,
    /// Landing distance from the 50 ft obstacle is not modelled; this is the ground roll (ft).
    pub landing_roll_ft: Option<f64>,
    /// Landing weight over takeoff weight.
    pub landing_beta: Option<f64>,
    /// Anti-skid brakes (0.38) or not (0.30).
    pub antiskid: bool,
    pub service_ceiling: Option<Point>,
    pub cruise_ceiling: Option<Point>,
    pub combat_ceiling: Option<Point>,
    /// Maximum level speed point; emitted as Ps = 500 ft/min.
    pub max_speed: Option<Point>,
    /// Sustained turn: point and load factor.
    pub sustained_turn: Option<(Point, f64)>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConstraintError {
    #[error("unknown class '{0}'")]
    UnknownClass(String),
    #[error("rule '{0}' or its value '{1}' is missing from the library")]
    Missing(String, String),
}

fn get(lib: &Library, rule: &str, key: &str) -> Result<f64, ConstraintError> {
    lib.rule(rule)
        .and_then(|r| r.values.get(key))
        .and_then(Param::si)
        .ok_or_else(|| ConstraintError::Missing(rule.into(), key.into()))
}

fn ft(m: f64) -> f64 {
    m / 0.3048
}

impl Library {
    /// `[[constraints]]` blocks for the class, with the specification's defining numbers.
    pub fn constraints_for(&self, class: &str, p: &Program) -> Result<String, ConstraintError> {
        let c = self
            .class(class)
            .ok_or_else(|| ConstraintError::UnknownClass(class.into()))?;
        let has = |id: &str| c.requirement.iter().any(|r| r.id == id);
        let mut s = format!(
            "# Constraints for class '{class}' from MIL-STD-3013 definitions (acd-requirements).\n\
             # Magnitudes are the program's. The solver has no per-constraint throttle setting, so the\n\
             # thrust named in each definition (maximum continuous, intermediate) is the project's.\n"
        );
        let obstacle = get(self, "takeoff.total_distance", "obstacle_height")?;
        let liftoff = get(self, "takeoff.liftoff_speed", "stall_speed_factor")?;
        let mu_roll = get(self, "friction.runway.dry", "mu_rolling")?;
        let hot = get(self, "atmosphere.hot_day_ground", "isa_offset_sl_k")?;
        if has("takeoff_total_distance") {
            if let Some(d) = p.takeoff_distance_ft {
                for (suffix, dt) in [
                    ("", 0.0),
                    (" hot day", if p.hot_day { hot } else { f64::NAN }),
                ] {
                    if dt.is_nan() {
                        continue;
                    }
                    let _ = write!(
                        s,
                        "\n[[constraints]]\nname = \"Takeoff {d:.0} ft over 50 ft{suffix} (MIL-STD-3013 3.2.8)\"\ntype = \"takeoff_roll\"\naltitude = \"{:.0} ft\"\ndistance = \"{d:.0} ft\"\nobstacle_height = \"{:.0} ft\"\nliftoff_speed_factor = {liftoff}\nmu = {mu_roll}\n",
                        p.field_elevation_ft,
                        ft(obstacle)
                    );
                    if dt != 0.0 {
                        let _ = writeln!(s, "delta_isa = {dt}");
                    }
                }
            }
        }
        if has("landing_distance") {
            if let Some(d) = p.landing_roll_ft {
                let touch = get(self, "landing.touchdown_speed_land", "stall_speed_factor")?;
                let mu = if p.antiskid {
                    get(self, "friction.runway.dry", "mu_braked_antiskid")?
                } else {
                    get(self, "friction.runway.dry", "mu_braked")?
                };
                let beta = p.landing_beta.unwrap_or(1.0);
                let _ = write!(
                    s,
                    "\n[[constraints]]\nname = \"Landing roll {d:.0} ft (MIL-STD-3013 3.8.3)\"\ntype = \"landing_roll\"\naltitude = \"{:.0} ft\"\ndistance = \"{d:.0} ft\"\nmodel = \"mattingly\"\ntouchdown_speed_factor = {touch}\nbraking_mu = {mu}\nbeta = {beta}\n",
                    p.field_elevation_ft
                );
            }
        }
        let ps_case = |s: &mut String,
                       name: &str,
                       pt: Point,
                       roc_rule: &str,
                       n: f64|
         -> Result<(), ConstraintError> {
            let ps = get(self, roc_rule, "ps")?;
            let _ = write!(
                s,
                "\n[[constraints]]\nname = \"{name} Ps {:.4} ft/s (MIL-STD-3013)\"\ntype = \"specific_excess_power\"\naltitude = \"{:.0} ft\"\nmach = {}\nn = {n}\nps = \"{:.4} ft/s\"\n",
                ft(ps),
                pt.altitude_ft,
                pt.mach,
                ft(ps)
            );
            Ok(())
        };
        if has("service_ceiling") {
            if let Some(pt) = p.service_ceiling {
                ps_case(&mut s, "Service ceiling", pt, "ceiling.service", 1.0)?;
            }
        }
        if has("cruise_ceiling") {
            if let Some(pt) = p.cruise_ceiling {
                ps_case(&mut s, "Cruise ceiling", pt, "ceiling.cruise", 1.0)?;
            }
        }
        if has("combat_ceiling") {
            if let Some(pt) = p.combat_ceiling {
                ps_case(&mut s, "Combat ceiling", pt, "ceiling.combat", 1.0)?;
            }
        }
        if has("level_max_speed") {
            if let Some(pt) = p.max_speed {
                let ps = get(
                    self,
                    "cruise.speed_definitions",
                    "level_speed_rate_of_climb_margin",
                )?;
                let _ = write!(
                    s,
                    "\n[[constraints]]\nname = \"Maximum speed M{} (Ps = 500 ft/min margin, MIL-STD-3013 3.5.16.1)\"\ntype = \"specific_excess_power\"\naltitude = \"{:.0} ft\"\nmach = {}\nn = 1.0\nps = \"{:.4} ft/s\"\n",
                    pt.mach,
                    pt.altitude_ft,
                    pt.mach,
                    ft(ps)
                );
            }
        }
        if has("sustained_turn") {
            if let Some((pt, n)) = p.sustained_turn {
                let _ = write!(
                    s,
                    "\n[[constraints]]\nname = \"Sustained {n} g turn M{} (Ps = 0, MIL-STD-3013 3.9.2.2.1)\"\ntype = \"turn\"\naltitude = \"{:.0} ft\"\nmach = {}\nn = {n}\n",
                    pt.mach, pt.altitude_ft, pt.mach
                );
            }
        }
        Ok(s)
    }
}
