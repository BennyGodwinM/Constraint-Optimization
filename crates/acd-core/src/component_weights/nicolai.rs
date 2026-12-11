//! Nicolai and Carichner, *Fundamentals of Aircraft and Airship Design, Vol. 1*, chapter 20,
//! section 20.2 (weight-estimation methods). British units, results in pounds.
//!
//! * [`estimate`]: section 20.2.1, "Conventional Metal Aircraft, Moderate Subsonic to Supersonic
//!   Performance", Eqs. 20.1 to 20.68 (book pp. 553 to 565).
//! * [`estimate_light_utility`]: section 20.2.2, "Conventional Metal Aircraft, Light Utility
//!   Aircraft" (up to about 300 kt), Eqs. 20.69 to 20.81 (book pp. 566 to 569).
//!
//! Every equation was transcribed from the rendered page, not the OCR text.
//!
//! Left out on purpose:
//! * Engine weight (20.2.1.2): the book says to use manufacturer data, so the bare engine weight
//!   is an input. Avionics (20.2.1.8) are likewise an input (the book defers to its Tables 8.6/8.7)
//!   and landing retardation devices (20.2.1.9) are an input of zero by default (book defers to
//!   chapter 10 and the engine data).
//! * Eq. 20.36/20.37 for a military passenger transport: the book lists surface controls only for
//!   "executive and commercial passenger" and "commercial and military cargo-troop" transports, so
//!   no surface-control weight is produced for [`Category::MilitaryPassenger`].
//! * Section 20.2.3 (composite percentage reductions) and 20.2.4 (low wing loading aircraft: a
//!   chart only, no equations).
//! * Ambiguity: `Int` in Eq. 20.75 is described only as "percentage of fuel tanks that are
//!   integral". The book does not say whether to enter 50 or 0.5, so the value is used exactly as
//!   supplied; see [`LightUtilityInputs::int_tanks`].
//! * No worked example in chapter 20 prints all inputs together with a result (Example 19.2 quotes
//!   2708 lb from Eq. 20.2 but omits `N` and `M0`), so the tests are hand calculations.

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

/// Aircraft class used to select between the book's per-class equations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    #[default]
    UsafFighter,
    UsnFighter,
    Bomber,
    Executive,
    CommercialLongRange,
    CommercialShortRange,
    MilitaryPassenger,
    MilitaryCargoTroop,
}

impl Category {
    fn is_fighter(self) -> bool {
        matches!(self, Category::UsafFighter | Category::UsnFighter)
    }
    fn is_transport(self) -> bool {
        !self.is_fighter() && self != Category::Bomber
    }
    fn is_exec_commercial(self) -> bool {
        matches!(
            self,
            Category::Executive | Category::CommercialLongRange | Category::CommercialShortRange
        )
    }
}

/// Wing weight equation: 20.1a, 20.1b or 20.2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WingMethod {
    UsafFighter,
    UsnFighter,
    #[default]
    Subsonic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMount {
    /// Eq. 20.22 (needs `afterburning`).
    #[default]
    BodyOrWingRootJet,
    /// Eq. 20.23.
    WingJetOrFan,
    /// Eq. 20.24.
    WingTurboprop,
    /// Eq. 20.25.
    WingReciprocating,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Starter {
    /// Eq. 20.26: one or two jets, cartridge/pneumatic.
    #[default]
    JetCartridgePneumatic,
    /// Eq. 20.27: one or two jets, electrical.
    JetElectric,
    /// Eq. 20.28: four or more jets, pneumatic.
    JetFourPlusPneumatic,
    /// Eq. 20.29.
    TurbopropPneumatic,
    /// Eq. 20.30.
    ReciprocatingElectric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Installation {
    /// Eqs. 20.8 and 20.9 (duct provisions and internal duct).
    Internal,
    /// Eq. 20.14.
    ExternalTurbojet,
    /// Eq. 20.15.
    ExternalTurbofan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spike {
    /// Eq. 20.11 (internal installations only).
    HalfRoundFixed,
    /// Eq. 20.12.
    FullRoundTranslating,
    /// Eq. 20.13.
    TranslatingExpanding,
}

/// Air induction system, section 20.2.1.2.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Induction {
    pub installation: Installation,
    /// Number of inlets `Ni`.
    pub n_i: f64,
    /// Capture area per inlet `Ai` (ft2).
    pub a_i: f64,
    /// Subsonic duct length per inlet `Ld` (ft).
    pub l_d: f64,
    /// Maximum static pressure at the compressor face `P2` (psia).
    pub p2: f64,
    /// Duct shape factor `KGEO`: 1.33 with two or more flat sides, else 1.0.
    pub k_geo: f64,
    /// Design (maximum) Mach number `MD`; sets `KTE` and `KM`.
    pub m_d: f64,
    /// Ramp length forward of the throat `Lr` (ft); variable-geometry ramps (Eq. 20.10) when `Some`.
    #[serde(default)]
    pub l_r: Option<f64>,
    #[serde(default)]
    pub spike: Option<Spike>,
}

/// `KTE` (page 556): 1 below Mach 3, `(MD + 2)/5` from 3 to 6.
pub fn k_te(m_d: f64) -> f64 {
    if m_d < 3.0 {
        1.0
    } else {
        (m_d + 2.0) / 5.0
    }
}

/// `KM` (page 556): 1.0 below Mach 1.4, 1.5 at or above.
pub fn k_m(m_d: f64) -> f64 {
    if m_d < 1.4 {
        1.0
    } else {
        1.5
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Propeller {
    /// Number of propellers `Np`, blades per propeller `NBL`, diameter `dp` (ft), rated shaft hp per engine.
    pub n_p: f64,
    pub n_bl: f64,
    pub d_p: f64,
    pub hp: f64,
    /// True for a turboprop (Eqs. 20.31 with `Kp` 24 above 1500 hp, and 20.32); false for a
    /// reciprocating engine (`Kp` 31.92, Eq. 20.33).
    pub turboprop: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceControls {
    /// Eq. 20.34 with `KSC` 106.10: USAF fighter, elevon without horizontal tail.
    FighterElevon,
    /// Eq. 20.34 with `KSC` 138.18: USAF fighter, horizontal tail.
    #[default]
    FighterTail,
    /// Eq. 20.34 with `KSC` 167.48: USAF fighter, variable-sweep wing.
    FighterVariableSweep,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AirCond {
    /// Eq. 20.65, fighter at high subsonic or supersonic speed.
    #[default]
    FighterHighSpeed,
    /// Eq. 20.66, fighter below about Mach 0.5, `KACAI` 108.64 (no wing or tail anti-icing).
    FighterSubsonicNoAntiIce,
    /// Eq. 20.66, `KACAI` 212.00 (wing and tail anti-icing).
    FighterSubsonicAntiIce,
    /// Eq. 20.67, `KACAI` 887.25 (bomber or military transport with wing and tail anti-icing).
    MilitaryAntiIce,
    /// Eq. 20.67, `KACAI` 748.15 (no wing or tail anti-icing, supersonic to Mach 2.5).
    MilitarySupersonicNoAntiIce,
    /// Eq. 20.67, `KACAI` 610.56 (no wing or tail anti-icing, subsonic).
    MilitarySubsonicNoAntiIce,
    /// Eq. 20.68, executive and commercial passenger-cargo transports.
    Commercial,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    pub category: Category,
    /// Takeoff weight `WTO` (lb) and ultimate load factor `N` (13.5 fighters, 4.5 bombers/transports).
    pub w_to: f64,
    pub n_ult: f64,
    /// Maximum dynamic pressure `q` (lb/ft2).
    pub q: f64,
    // Wing
    pub wing_method: WingMethod,
    /// `KPIV`: 1.0 fixed wing, 1.175 variable sweep (20.1a/b).
    #[serde(default = "one")]
    pub k_piv: f64,
    pub s_w: f64,
    pub aspect_ratio: f64,
    pub taper: f64,
    pub t_c: f64,
    /// Leading-edge sweep (rad), used by 20.1a/b.
    pub sweep_le: f64,
    /// Half-chord sweep (rad) and maximum Mach number at sea level `M0`, used by 20.2 and 20.3b.
    pub sweep_half: f64,
    pub m0: f64,
    // Horizontal tail (20.3a)
    pub s_ht: f64,
    pub b_ht: f64,
    /// Horizontal tail root thickness (ft).
    pub t_r_ht: f64,
    /// Wing mac (ft) and tail moment arm `Lt` (ft).
    pub mac_wing: f64,
    pub l_t: f64,
    // Vertical tail (20.3b)
    pub ht_over_hv: f64,
    pub s_vt: f64,
    /// Rudder area `Sr` (ft2); the book suggests `Sr/SV = 0.3` if unknown.
    pub s_r: f64,
    pub aspect_ratio_vt: f64,
    pub taper_vt: f64,
    pub sweep_vt: f64,
    // Fuselage (20.4, 20.5)
    /// True for inlets on the fuselage (`KINL` 1.25), else 1.0.
    pub inlets_on_fuselage: bool,
    pub fuselage_length: f64,
    pub fuselage_height: f64,
    // Propulsion
    pub n_e: f64,
    /// Bare engine weight each (lb).
    pub w_eng: f64,
    pub induction: Option<Induction>,
    pub engine_mount: EngineMount,
    pub afterburning: bool,
    pub starter: Starter,
    pub propeller: Option<Propeller>,
    /// Fuselage length `Lf` is `fuselage_length`; wing span `b` (ft).
    pub span: f64,
    /// Fuel: wing and fuselage gallons.
    pub fuel_gal_wing: f64,
    pub fuel_gal_fuselage: f64,
    /// Bladder cells are used (otherwise integral tanks, and 20.16/20.17 are skipped).
    pub bladder_cells: bool,
    pub self_sealing: bool,
    pub in_flight_refuel: bool,
    pub dump_and_drain: bool,
    pub cg_control: bool,
    // Systems
    pub surface_controls: SurfaceControls,
    /// Total surface control area `STOT` (ft2) for bombers, Eq. 20.38.
    pub s_tot: f64,
    pub n_pilots: f64,
    /// Turbine (20.40) or reciprocating (20.41) engine instruments.
    pub turbine_engines: bool,
    /// Installed electronics weight `WTRON` (lb), an input (book defers to Tables 8.6 and 8.7).
    pub w_tron: f64,
    // Furnishings
    pub n_crew: f64,
    pub n_pass: f64,
    pub n_troops: f64,
    pub n_attendants: f64,
    pub n_flight_deck_stations: f64,
    pub n_bunks: f64,
    pub ejection_seats: bool,
    pub survival_kit: bool,
    /// Ultimate cabin pressure `PC` (psi) for 20.60.
    pub p_c: f64,
    pub baggage_preload: bool,
    pub air_cond: AirCond,
    /// Pressurized or occupied volume `VPR` (ft3).
    pub v_pr: f64,
    /// Landing retardation devices (lb), from chapter 10 (input).
    #[serde(default)]
    pub w_retardation: f64,
}

fn one() -> f64 {
    1.0
}

/// Eq. 20.1a (USAF) and 20.1b (USN) share a form; the constants differ.
fn fighter_wing(i: &Inputs, c: f64, e_main: f64, e_ar: f64, e_s: f64) -> f64 {
    let bracket = (i.sweep_le.tan() - 2.0 * (1.0 - i.taper) / (i.aspect_ratio * (1.0 + i.taper)))
        .powi(2)
        + 1.0;
    c * (i.k_piv * i.n_ult * i.w_to / i.t_c * bracket * 1.0e-6).powf(e_main)
        * ((1.0 + i.taper) * i.aspect_ratio).powf(e_ar)
        * i.s_w.powf(e_s)
}

/// Eq. 20.2, subsonic military and commercial wing.
pub fn wing_subsonic(i: &Inputs) -> f64 {
    0.00428
        * i.s_w.powf(0.48)
        * i.aspect_ratio
        * i.m0.powf(0.43)
        * (i.w_to * i.n_ult).powf(0.84)
        * i.taper.powf(0.14)
        / ((100.0 * i.t_c).powf(0.76) * i.sweep_half.cos().powf(1.54))
}

/// Total fuel-system weight from Eqs. 20.16 to 20.21, as `(label, eq, lb)`.
fn fuel_system(i: &Inputs) -> Vec<(&'static str, &'static str, f64)> {
    let mut v = Vec::new();
    let f = (i.fuel_gal_wing + i.fuel_gal_fuselage) * 1.0e-2;
    if i.bladder_cells {
        if i.self_sealing {
            v.push((
                "Fuel bladder cells (self-sealing)",
                "Nicolai Eq. 20.16",
                41.6 * f.powf(0.818),
            ));
        } else {
            v.push((
                "Fuel bladder cells",
                "Nicolai Eq. 20.17",
                23.10 * f.powf(0.758),
            ));
        }
        v.push((
            "Fuel bladder backing and supports",
            "Nicolai Eq. 20.18",
            7.91 * f.powf(0.854),
        ));
    }
    if i.in_flight_refuel {
        v.push((
            "In-flight refuel system",
            "Nicolai Eq. 20.19",
            13.64 * f.powf(0.392),
        ));
    }
    if i.dump_and_drain {
        v.push((
            "Dump-and-drain system",
            "Nicolai Eq. 20.20",
            7.38 * f.powf(0.458),
        ));
    }
    if i.cg_control {
        v.push((
            "C.G. control system",
            "Nicolai Eq. 20.21",
            28.38 * f.powf(0.442),
        ));
    }
    v
}

/// Section 20.2.1. Components whose inputs are absent (no inlet, no propeller) are omitted.
pub fn estimate(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Nicolai & Carichner 20.2.1 (conventional metal, moderate)");
    let cat = i.category;
    let nw = i.w_to * i.n_ult;

    // Structure
    let (wing, src) = match i.wing_method {
        WingMethod::UsafFighter => (
            fighter_wing(i, 3.08, 0.593, 0.89, 0.741),
            "Nicolai Eq. 20.1a",
        ),
        WingMethod::UsnFighter => (
            fighter_wing(i, 19.29, 0.464, 0.70, 0.58),
            "Nicolai Eq. 20.1b",
        ),
        WingMethod::Subsonic => (wing_subsonic(i), "Nicolai Eq. 20.2"),
    };
    b.push("Wing", Group::Structure, wing, src);

    let g_h = nw.powf(0.813)
        * i.s_ht.powf(0.584)
        * (i.b_ht / i.t_r_ht).powf(0.033)
        * (i.mac_wing / i.l_t).powf(0.28);
    b.push(
        "Horizontal tail",
        Group::Structure,
        0.0034 * g_h.powf(0.915),
        "Nicolai Eq. 20.3a",
    );

    let g_v = (1.0 + i.ht_over_hv).powf(0.5)
        * nw.powf(0.363)
        * i.s_vt.powf(1.089)
        * i.m0.powf(0.601)
        * i.l_t.powf(-0.726)
        * (1.0 + i.s_r / i.s_vt).powf(0.217)
        * i.aspect_ratio_vt.powf(0.337)
        * (1.0 + i.taper_vt).powf(0.363)
        * i.sweep_vt.cos().powf(-0.484);
    b.push(
        "Vertical tail",
        Group::Structure,
        0.19 * g_v.powf(1.014),
        "Nicolai Eq. 20.3b",
    );

    let k_inl: f64 = if i.inlets_on_fuselage { 1.25 } else { 1.0 };
    let (fus, src) = if cat == Category::UsnFighter {
        (
            11.03
                * k_inl.powf(1.23)
                * (i.q * 1e-2).powf(0.245)
                * (i.w_to * 1e-3).powf(0.98)
                * (i.fuselage_length / i.fuselage_height).powf(0.61),
            "Nicolai Eq. 20.5",
        )
    } else {
        (
            10.43
                * k_inl.powf(1.42)
                * (i.q * 1e-2).powf(0.283)
                * (i.w_to * 1e-3).powf(0.95)
                * (i.fuselage_length / i.fuselage_height).powf(0.71),
            "Nicolai Eq. 20.4",
        )
    };
    b.push("Fuselage", Group::Structure, fus, src);

    let (gear, src) = if cat == Category::UsnFighter {
        (129.1 * (i.w_to * 1e-3).powf(0.66), "Nicolai Eq. 20.7")
    } else {
        (62.21 * (i.w_to * 1e-3).powf(0.84), "Nicolai Eq. 20.6")
    };
    b.push("Landing gear", Group::Structure, gear, src);

    // Propulsion
    b.push(
        "Engines (bare)",
        Group::Propulsion,
        i.n_e * i.w_eng,
        "Input: engine data (20.2.1.2)",
    );
    if let Some(ind) = &i.induction {
        push_induction(&mut b, ind);
    }
    let fs = fuel_system(i);
    let w_fs: f64 = fs.iter().map(|x| x.2).sum();
    for (n, s, w) in fs {
        b.push(n, Group::Propulsion, w, s);
    }
    let (ec, src) = match i.engine_mount {
        EngineMount::BodyOrWingRootJet => {
            let k = if i.afterburning { 1.080 } else { 0.686 };
            (
                k * (i.fuselage_length * i.n_e).powf(0.792),
                "Nicolai Eq. 20.22",
            )
        }
        EngineMount::WingJetOrFan => (
            88.46 * ((i.fuselage_length + i.span) * i.n_e * 1e-2).powf(0.294),
            "Nicolai Eq. 20.23",
        ),
        EngineMount::WingTurboprop => (
            56.84 * ((i.fuselage_length + i.span) * i.n_e * 1e-2).powf(0.514),
            "Nicolai Eq. 20.24",
        ),
        EngineMount::WingReciprocating => (
            60.27 * ((i.fuselage_length + i.span) * i.n_e * 1e-2).powf(0.724),
            "Nicolai Eq. 20.25",
        ),
    };
    b.push("Engine controls", Group::Propulsion, ec, src);
    let ne_w = i.n_e * i.w_eng * 1e-3;
    let (st, src) = match i.starter {
        Starter::JetCartridgePneumatic => (9.33 * ne_w.powf(1.078), "Nicolai Eq. 20.26"),
        Starter::JetElectric => (38.93 * ne_w.powf(0.918), "Nicolai Eq. 20.27"),
        Starter::JetFourPlusPneumatic => (49.19 * ne_w.powf(0.541), "Nicolai Eq. 20.28"),
        Starter::TurbopropPneumatic => (12.05 * ne_w.powf(1.458), "Nicolai Eq. 20.29"),
        Starter::ReciprocatingElectric => (50.38 * ne_w.powf(0.459), "Nicolai Eq. 20.30"),
    };
    b.push("Starter", Group::Propulsion, st, src);
    if let Some(p) = &i.propeller {
        let kp = if p.turboprop && p.hp > 1500.0 {
            24.00
        } else {
            31.92
        };
        b.push(
            "Propellers",
            Group::Propulsion,
            kp * p.n_p * p.n_bl.powf(0.391) * (p.d_p * p.hp * 1e-3).powf(0.782),
            "Nicolai Eq. 20.31",
        );
        let x = p.n_p * p.d_p * p.hp * 1e-3;
        if p.turboprop {
            b.push(
                "Propeller controls",
                Group::Propulsion,
                0.322 * p.n_bl.powf(0.589) * x.powf(1.178),
                "Nicolai Eq. 20.32",
            );
        } else {
            b.push(
                "Propeller controls",
                Group::Propulsion,
                4.552 * p.n_bl.powf(0.379) * x.powf(0.759),
                "Nicolai Eq. 20.33",
            );
        }
    }

    // Surface controls plus hydraulics and pneumatics
    match cat {
        Category::UsafFighter => {
            let k = match i.surface_controls {
                SurfaceControls::FighterElevon => 106.10,
                SurfaceControls::FighterTail => 138.18,
                SurfaceControls::FighterVariableSweep => 167.48,
            };
            b.push(
                "Surface controls",
                Group::Systems,
                k * (i.w_to * 1e-3).powf(0.581),
                "Nicolai Eq. 20.34",
            );
        }
        Category::UsnFighter => b.push(
            "Surface controls",
            Group::Systems,
            23.77 * (i.w_to * 1e-3).powf(1.10),
            "Nicolai Eq. 20.35",
        ),
        Category::Executive | Category::CommercialLongRange | Category::CommercialShortRange => b
            .push(
                "Surface controls",
                Group::Systems,
                56.01 * (i.w_to * i.q * 1e-5).powf(0.576),
                "Nicolai Eq. 20.36",
            ),
        Category::MilitaryCargoTroop => b.push(
            "Surface controls",
            Group::Systems,
            15.96 * (i.w_to * i.q * 1e-5).powf(0.815),
            "Nicolai Eq. 20.37",
        ),
        Category::Bomber => b.push(
            "Surface controls",
            Group::Systems,
            1.049 * (i.s_tot * i.q * 1e-3).powf(1.21),
            "Nicolai Eq. 20.38",
        ),
        Category::MilitaryPassenger => {}
    }

    // Instruments
    let w3 = i.w_to * 1e-3;
    b.push(
        "Flight instruments",
        Group::Systems,
        i.n_pilots * (15.0 + 0.032 * w3),
        "Nicolai Eq. 20.39",
    );
    if i.turbine_engines {
        b.push(
            "Engine instruments",
            Group::Systems,
            i.n_e * (4.80 + 0.006 * w3),
            "Nicolai Eq. 20.40",
        );
    } else {
        b.push(
            "Engine instruments",
            Group::Systems,
            i.n_e * (7.40 + 0.046 * w3),
            "Nicolai Eq. 20.41",
        );
    }
    b.push(
        "Miscellaneous instruments",
        Group::Systems,
        0.15 * w3,
        "Nicolai Eq. 20.42",
    );

    // Electrical, from W_FS x W_TRON
    let x = w_fs * i.w_tron * 1e-3;
    let (el, src) = match cat {
        Category::UsafFighter => (426.17 * x.powf(0.510), "Nicolai Eq. 20.43"),
        Category::UsnFighter => (346.98 * x.powf(0.509), "Nicolai Eq. 20.44"),
        Category::Bomber => (185.46 * x.powf(1.286), "Nicolai Eq. 20.45"),
        _ => (1162.66 * x.powf(0.506), "Nicolai Eq. 20.46"),
    };
    b.push("Electrical", Group::Systems, el, src);

    push_furnishings(&mut b, i);

    // Air conditioning and anti-icing
    let fighter_x = (i.w_tron * 200.0 * i.n_crew) * 1e-3;
    let ac = match i.air_cond {
        AirCond::FighterHighSpeed => Some((210.66 * fighter_x.powf(0.735), "Nicolai Eq. 20.65")),
        AirCond::FighterSubsonicNoAntiIce => {
            Some((108.64 * fighter_x.powf(0.538), "Nicolai Eq. 20.66"))
        }
        AirCond::FighterSubsonicAntiIce => {
            Some((212.00 * fighter_x.powf(0.538), "Nicolai Eq. 20.66"))
        }
        AirCond::MilitaryAntiIce => {
            Some((887.25 * (i.v_pr * 1e-2).powf(0.242), "Nicolai Eq. 20.67"))
        }
        AirCond::MilitarySupersonicNoAntiIce => {
            Some((748.15 * (i.v_pr * 1e-2).powf(0.242), "Nicolai Eq. 20.67"))
        }
        AirCond::MilitarySubsonicNoAntiIce => {
            Some((610.56 * (i.v_pr * 1e-2).powf(0.242), "Nicolai Eq. 20.67"))
        }
        AirCond::Commercial => Some((
            469.30 * (i.v_pr * (i.n_crew + i.n_attendants + i.n_pass) * 1e-4).powf(0.419),
            "Nicolai Eq. 20.68",
        )),
    };
    if let Some((w, s)) = ac {
        b.push("Air conditioning and anti-icing", Group::Equipment, w, s);
    }
    b.push(
        "Avionics (installed)",
        Group::Equipment,
        i.w_tron,
        "Input: Tables 8.6/8.7 (20.2.1.8)",
    );
    if i.w_retardation > 0.0 {
        b.push(
            "Landing retardation devices",
            Group::Equipment,
            i.w_retardation,
            "Input: chapter 10 (20.2.1.9)",
        );
    }
    b
}

fn push_induction(b: &mut Buildup, d: &Induction) {
    let ni = d.n_i;
    match d.installation {
        Installation::Internal => {
            b.push(
                "Duct provisions",
                Group::Propulsion,
                0.32 * ni * d.l_d * d.a_i.powf(0.65) * d.p2.powf(0.6),
                "Nicolai Eq. 20.8",
            );
            let w =
                1.735 * (ni * d.l_d * d.a_i.powf(0.5) * d.p2 * d.k_geo * k_m(d.m_d)).powf(0.7331);
            b.push("Internal duct", Group::Propulsion, w, "Nicolai Eq. 20.9");
        }
        Installation::ExternalTurbojet => {
            let w = 3.00 * ni * (d.a_i.powf(0.5) * d.l_d * d.p2).powf(0.731);
            b.push(
                "External cowl and duct (turbojet)",
                Group::Propulsion,
                w,
                "Nicolai Eq. 20.14",
            );
        }
        Installation::ExternalTurbofan => {
            let w = 7.435 * ni * (d.l_d * d.a_i.powf(0.5) * d.p2).powf(0.731);
            b.push(
                "External cowl and duct (turbofan)",
                Group::Propulsion,
                w,
                "Nicolai Eq. 20.15",
            );
        }
    }
    if let Some(l_r) = d.l_r {
        let w = 4.079 * (ni * l_r * d.a_i.powf(0.5) * k_te(d.m_d)).powf(1.201);
        b.push(
            "Variable-geometry ramps",
            Group::Propulsion,
            w,
            "Nicolai Eq. 20.10",
        );
    }
    if let Some(s) = d.spike {
        let (w, src) = match s {
            Spike::HalfRoundFixed => (12.53 * ni * d.a_i, "Nicolai Eq. 20.11"),
            Spike::FullRoundTranslating => (15.65 * ni * d.a_i, "Nicolai Eq. 20.12"),
            Spike::TranslatingExpanding => (51.8 * ni * d.a_i, "Nicolai Eq. 20.13"),
        };
        b.push("Inlet spike", Group::Propulsion, w, src);
    }
}

fn push_furnishings(b: &mut Buildup, i: &Inputs) {
    let cat = i.category;
    let w3 = i.w_to * 1e-3;
    if cat.is_fighter() {
        b.push(
            "Ejection seats",
            Group::Equipment,
            22.89 * (i.n_crew * i.q * 1e-2).powf(0.743),
            "Nicolai Eq. 20.47",
        );
        b.push(
            "Miscellaneous and emergency equipment",
            Group::Equipment,
            106.61 * (i.n_crew * i.w_to * 1e-5).powf(0.585),
            "Nicolai Eq. 20.48",
        );
    } else if cat == Category::Bomber {
        if i.ejection_seats {
            let k = if i.survival_kit { 149.12 } else { 99.54 };
            b.push(
                "Crew seats (ejection)",
                Group::Equipment,
                k * i.n_crew.powf(1.20),
                "Nicolai Eq. 20.50",
            );
        } else {
            b.push(
                "Crew seats (fixed)",
                Group::Equipment,
                83.23 * i.n_crew.powf(0.726),
                "Nicolai Eq. 20.49",
            );
        }
        b.push(
            "Oxygen system",
            Group::Equipment,
            16.89 * i.n_crew.powf(1.494),
            "Nicolai Eq. 20.51",
        );
        if i.n_bunks > 0.0 {
            b.push(
                "Crew bunks",
                Group::Equipment,
                12.18 * i.n_bunks.powf(1.085),
                "Nicolai Eq. 20.52",
            );
        }
    }
    if cat.is_transport() {
        b.push(
            "Flight deck seats",
            Group::Equipment,
            54.99 * i.n_flight_deck_stations,
            "Nicolai Eq. 20.53",
        );
        if cat.is_exec_commercial() {
            b.push(
                "Passenger seats",
                Group::Equipment,
                32.03 * i.n_pass,
                "Nicolai Eq. 20.54",
            );
            let k_lav = match cat {
                Category::Executive => 3.90,
                Category::CommercialLongRange => 1.11,
                _ => 0.31,
            };
            b.push(
                "Lavatories and water",
                Group::Equipment,
                k_lav * i.n_pass.powf(1.33),
                "Nicolai Eq. 20.56",
            );
            // The book lists executive aircraft (Learjet, Citation, King Air) under short range.
            let k_buf = if cat == Category::CommercialLongRange {
                5.68
            } else {
                1.02
            };
            b.push(
                "Food provisions",
                Group::Equipment,
                k_buf * i.n_pass.powf(1.12),
                "Nicolai Eq. 20.58",
            );
            b.push(
                "Cabin windows",
                Group::Equipment,
                109.33 * (i.n_pass * (1.0 + i.p_c) * 1e-2).powf(0.505),
                "Nicolai Eq. 20.60",
            );
            b.push(
                "Miscellaneous furnishings",
                Group::Equipment,
                0.771 * w3,
                "Nicolai Eq. 20.62",
            );
        } else {
            b.push(
                "Troop seats",
                Group::Equipment,
                11.17 * i.n_troops,
                "Nicolai Eq. 20.55",
            );
            b.push(
                "Lavatories and water",
                Group::Equipment,
                1.11 * i.n_pass.powf(1.33),
                "Nicolai Eq. 20.57",
            );
            if cat == Category::MilitaryPassenger {
                b.push(
                    "Miscellaneous furnishings",
                    Group::Equipment,
                    0.771 * w3,
                    "Nicolai Eq. 20.63",
                );
            } else {
                b.push(
                    "Miscellaneous furnishings",
                    Group::Equipment,
                    0.618 * w3.powf(0.839),
                    "Nicolai Eq. 20.64",
                );
            }
        }
        b.push(
            "Oxygen system",
            Group::Equipment,
            7.00 * (i.n_crew + i.n_pass + i.n_attendants).powf(0.702),
            "Nicolai Eq. 20.59",
        );
        let k_cbc = if i.baggage_preload { 0.316 } else { 0.0646 };
        b.push(
            "Baggage and cargo handling",
            Group::Equipment,
            k_cbc * i.n_pass.powf(1.456),
            "Nicolai Eq. 20.61",
        );
    }
}

/// Section 20.2.2 inputs (light utility aircraft).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightUtilityInputs {
    pub w_to: f64,
    /// Ultimate load factor `N` (1.5 x limit load factor).
    pub n_ult: f64,
    pub aspect_ratio: f64,
    /// Wing quarter-chord sweep (rad).
    pub sweep_quarter: f64,
    pub s_w: f64,
    pub taper: f64,
    pub t_c: f64,
    /// Equivalent maximum airspeed at sea level `Ve` (kt).
    pub v_e: f64,
    // Fuselage: length, maximum width and depth (ft).
    pub length: f64,
    pub width: f64,
    pub depth: f64,
    // Horizontal tail: area (ft2), arm from wing 1/4 mac to tail 1/4 mac (ft), span (ft), root thickness (in).
    pub s_h: f64,
    pub l_tail: f64,
    pub b_h: f64,
    pub t_hr_in: f64,
    // Vertical tail: area (ft2), span (ft), root thickness (in).
    pub s_v: f64,
    pub b_v: f64,
    pub t_vr_in: f64,
    // Landing gear: main strut length (in), landing weight (lb; W_TO minus 60 percent fuel if unknown), ultimate factor.
    pub l_lg_in: f64,
    pub w_land: f64,
    pub n_land: f64,
    // Propulsion
    pub n_e: f64,
    pub w_eng: f64,
    /// Total fuel (gal), integral-tank figure `Int` (see module docs), number of separate tanks.
    pub fuel_gal: f64,
    pub int_tanks: f64,
    pub n_tanks: f64,
    /// Powered (Eq. 20.76) or unpowered (Eq. 20.77) surface controls.
    pub powered_controls: bool,
    pub n_crew: f64,
    pub n_pass: f64,
    /// Maximum dynamic pressure `q` (lb/ft2).
    pub q: f64,
    /// Bare avionics weight `WAU` (lb), uninstalled.
    pub w_au: f64,
    /// Pressurised: add cabin windows, Eq. 20.60, with ultimate cabin pressure (psi).
    pub pressurised: bool,
    pub p_c: f64,
    /// Air conditioning and anti-icing fitted (Eq. 20.80), with `ME` the equivalent sea-level maximum Mach number.
    pub air_conditioned: bool,
    pub m_e: f64,
}

/// Section 20.2.2: light utility aircraft.
pub fn estimate_light_utility(i: &LightUtilityInputs) -> Buildup {
    let mut b = Buildup::new("Nicolai & Carichner 20.2.2 (conventional metal, light utility)");
    let wn = i.w_to * i.n_ult / 1e5;

    // 20.69
    let wing = 96.948
        * (wn.powf(0.65)
            * (i.aspect_ratio / i.sweep_quarter.cos()).powf(0.57)
            * (i.s_w / 100.0).powf(0.61)
            * ((1.0 + i.taper) / (2.0 * i.t_c)).powf(0.36)
            * (1.0 + i.v_e / 500.0).powf(0.5))
        .powf(0.993);
    b.push("Wing", Group::Structure, wing, "Nicolai Eq. 20.69");
    // 20.70
    let fus = 200.0
        * (wn.powf(0.286)
            * (i.length / 10.0).powf(0.857)
            * ((i.width + i.depth) / 10.0)
            * (i.v_e / 100.0).powf(0.338))
        .powf(1.1);
    b.push("Fuselage", Group::Structure, fus, "Nicolai Eq. 20.70");
    // 20.71
    let ht = 127.0
        * (wn.powf(0.87)
            * (i.s_h / 100.0).powf(1.2)
            * (i.l_tail / 10.0).powf(0.483)
            * (i.b_h / i.t_hr_in).powf(0.5))
        .powf(0.458);
    b.push("Horizontal tail", Group::Structure, ht, "Nicolai Eq. 20.71");
    // 20.72 (no outer exponent)
    let vt = 98.5 * (wn.powf(0.87) * (i.s_v / 100.0).powf(1.2) * (i.b_v / i.t_vr_in).powf(0.5));
    b.push("Vertical tail", Group::Structure, vt, "Nicolai Eq. 20.72");
    // 20.73
    let lg = 0.054 * i.l_lg_in.powf(0.501) * (i.w_land * i.n_land).powf(0.684);
    b.push("Landing gear", Group::Structure, lg, "Nicolai Eq. 20.73");

    // 20.74 includes mounting and air induction, not the fuel system
    b.push(
        "Installed propulsion units",
        Group::Propulsion,
        2.575 * i.w_eng.powf(0.922) * i.n_e,
        "Nicolai Eq. 20.74",
    );
    // 20.75
    let fs = 2.49
        * (i.fuel_gal.powf(0.6)
            * (1.0 / (1.0 + i.int_tanks)).powf(0.3)
            * i.n_tanks.powf(0.2)
            * i.n_e.powf(0.13))
        .powf(1.21);
    b.push("Fuel system", Group::Propulsion, fs, "Nicolai Eq. 20.75");

    let sc = if i.powered_controls {
        (1.08 * i.w_to.powf(0.7), "Nicolai Eq. 20.76")
    } else {
        (1.066 * i.w_to.powf(0.626), "Nicolai Eq. 20.77")
    };
    b.push("Surface controls", Group::Systems, sc.0, sc.1);

    // 20.81 then 20.78
    let w_tron = 2.117 * i.w_au.powf(0.933);
    b.push(
        "Electrical",
        Group::Systems,
        426.0 * ((fs + w_tron) / 1000.0).powf(0.51),
        "Nicolai Eq. 20.78",
    );

    b.push(
        "Avionics (installed)",
        Group::Equipment,
        w_tron,
        "Nicolai Eq. 20.81",
    );
    b.push(
        "Crew seats",
        Group::Equipment,
        34.5 * i.n_crew * i.q.powf(0.25),
        "Nicolai Eq. 20.79",
    );
    if i.n_pass > 0.0 {
        b.push(
            "Passenger seats",
            Group::Equipment,
            32.03 * i.n_pass,
            "Nicolai Eq. 20.54 (via 20.2.2.5)",
        );
    }
    b.push(
        "Miscellaneous furnishings",
        Group::Equipment,
        0.771 * i.w_to * 1e-3,
        "Nicolai Eq. 20.62 (via 20.2.2.5)",
    );
    if i.pressurised {
        b.push(
            "Cabin windows",
            Group::Equipment,
            109.33 * (i.n_pass * (1.0 + i.p_c) * 1e-2).powf(0.505),
            "Nicolai Eq. 20.60 (via 20.2.2.5)",
        );
    }
    if i.air_conditioned {
        let ac = 0.265
            * i.w_to.powf(0.52)
            * (i.n_crew + i.n_pass).powf(0.68)
            * w_tron.powf(0.17)
            * i.m_e.powf(0.08);
        b.push(
            "Air conditioning and anti-icing",
            Group::Equipment,
            ac,
            "Nicolai Eq. 20.80",
        );
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} vs {b}");
    }

    fn transport() -> Inputs {
        Inputs {
            category: Category::CommercialShortRange,
            w_to: 100_000.0,
            n_ult: 4.5,
            q: 400.0,
            wing_method: WingMethod::Subsonic,
            k_piv: 1.0,
            s_w: 1000.0,
            aspect_ratio: 8.0,
            taper: 0.3,
            t_c: 0.12,
            sweep_half: 0.4,
            m0: 0.7,
            s_ht: 250.0,
            b_ht: 35.0,
            t_r_ht: 1.2,
            mac_wing: 12.0,
            l_t: 45.0,
            ht_over_hv: 0.0,
            s_vt: 150.0,
            s_r: 45.0,
            aspect_ratio_vt: 1.5,
            taper_vt: 0.4,
            sweep_vt: 0.5,
            fuselage_length: 90.0,
            fuselage_height: 10.0,
            n_e: 2.0,
            w_eng: 3000.0,
            engine_mount: EngineMount::WingJetOrFan,
            starter: Starter::JetElectric,
            span: 90.0,
            fuel_gal_wing: 4000.0,
            fuel_gal_fuselage: 0.0,
            n_pilots: 2.0,
            turbine_engines: true,
            w_tron: 1500.0,
            n_crew: 2.0,
            n_pass: 60.0,
            n_attendants: 2.0,
            n_flight_deck_stations: 2.0,
            p_c: 8.0,
            air_cond: AirCond::Commercial,
            v_pr: 5000.0,
            ..Default::default()
        }
    }

    #[test]
    fn subsonic_wing_matches_hand_calculation() {
        let i = transport();
        let want = 0.00428
            * 1000f64.powf(0.48)
            * 8.0
            * 0.7f64.powf(0.43)
            * (100_000f64 * 4.5).powf(0.84)
            * 0.3f64.powf(0.14)
            / (12f64.powf(0.76) * 0.4f64.cos().powf(1.54));
        close(estimate(&i).get("Wing").unwrap(), want);
        close(wing_subsonic(&i), want);
    }

    #[test]
    fn fighter_wing_uses_bracketed_form() {
        let mut i = transport();
        i.wing_method = WingMethod::UsafFighter;
        i.k_piv = 1.0;
        i.sweep_le = 0.6;
        // tan(0.6) - 2(0.7)/(8*1.3) = 0.684137 - 0.134615; squared + 1 times 1e-6 inside the 0.593 power.
        let br = (0.6f64.tan() - 2.0 * 0.7 / (8.0 * 1.3)).powi(2) + 1.0;
        let want = 3.08
            * (4.5 * 100_000.0 / 0.12 * br * 1e-6).powf(0.593)
            * (1.3f64 * 8.0).powf(0.89)
            * 1000f64.powf(0.741);
        close(estimate(&i).get("Wing").unwrap(), want);
    }

    #[test]
    fn tails_fuselage_gear() {
        let i = transport();
        let b = estimate(&i);
        let nw = 450_000f64;
        let gh = nw.powf(0.813)
            * 250f64.powf(0.584)
            * (35.0f64 / 1.2).powf(0.033)
            * (12.0f64 / 45.0).powf(0.28);
        close(b.get("Horizontal tail").unwrap(), 0.0034 * gh.powf(0.915));
        let gv = nw.powf(0.363)
            * 150f64.powf(1.089)
            * 0.7f64.powf(0.601)
            * 45f64.powf(-0.726)
            * 1.3f64.powf(0.217)
            * 1.5f64.powf(0.337)
            * 1.4f64.powf(0.363)
            * 0.5f64.cos().powf(-0.484);
        close(b.get("Vertical tail").unwrap(), 0.19 * gv.powf(1.014));
        close(
            b.get("Fuselage").unwrap(),
            10.43 * 4f64.powf(0.283) * 100f64.powf(0.95) * 9f64.powf(0.71),
        );
        close(b.get("Landing gear").unwrap(), 62.21 * 100f64.powf(0.84));
    }

    #[test]
    fn systems_and_furnishings() {
        let b = estimate(&transport());
        close(
            b.get("Engine controls").unwrap(),
            88.46 * (180.0f64 * 2.0 * 1e-2).powf(0.294),
        );
        close(b.get("Starter").unwrap(), 38.93 * 6.0f64.powf(0.918));
        close(
            b.get("Surface controls").unwrap(),
            56.01 * (100_000.0f64 * 400.0 * 1e-5).powf(0.576),
        );
        close(b.get("Flight instruments").unwrap(), 2.0 * (15.0 + 3.2));
        close(b.get("Engine instruments").unwrap(), 2.0 * (4.80 + 0.6));
        close(b.get("Miscellaneous instruments").unwrap(), 15.0);
        close(b.get("Passenger seats").unwrap(), 32.03 * 60.0);
        close(
            b.get("Lavatories and water").unwrap(),
            0.31 * 60f64.powf(1.33),
        );
        close(b.get("Food provisions").unwrap(), 1.02 * 60f64.powf(1.12));
        close(b.get("Oxygen system").unwrap(), 7.0 * 64f64.powf(0.702));
        close(
            b.get("Cabin windows").unwrap(),
            109.33 * (60.0f64 * 9.0 * 1e-2).powf(0.505),
        );
        close(
            b.get("Baggage and cargo handling").unwrap(),
            0.0646 * 60f64.powf(1.456),
        );
        close(b.get("Miscellaneous furnishings").unwrap(), 77.1);
        close(
            b.get("Air conditioning and anti-icing").unwrap(),
            469.30 * (5000.0f64 * 64.0 * 1e-4).powf(0.419),
        );
        // No bladder cells: fuel-system weight is zero, so the electrical weight is 0.
        close(b.get("Electrical").unwrap(), 0.0);
    }

    #[test]
    fn fuel_system_feeds_electrical_for_fighter() {
        let mut i = transport();
        i.category = Category::UsafFighter;
        i.bladder_cells = true;
        i.self_sealing = true;
        i.fuel_gal_wing = 600.0;
        i.fuel_gal_fuselage = 400.0;
        i.in_flight_refuel = true;
        let b = estimate(&i);
        let f = 10.0f64;
        let w_fs = 41.6 * f.powf(0.818) + 7.91 * f.powf(0.854) + 13.64 * f.powf(0.392);
        close(
            b.get("Fuel bladder cells (self-sealing)").unwrap(),
            41.6 * f.powf(0.818),
        );
        close(
            b.get("Electrical").unwrap(),
            426.17 * (w_fs * 1500.0 * 1e-3).powf(0.510),
        );
    }

    #[test]
    fn induction_system() {
        let mut i = transport();
        i.induction = Some(Induction {
            installation: Installation::Internal,
            n_i: 2.0,
            a_i: 9.0,
            l_d: 12.0,
            p2: 20.0,
            k_geo: 1.33,
            m_d: 2.0,
            l_r: Some(5.0),
            spike: Some(Spike::FullRoundTranslating),
        });
        let b = estimate(&i);
        close(
            b.get("Duct provisions").unwrap(),
            0.32 * 2.0 * 12.0 * 9f64.powf(0.65) * 20f64.powf(0.6),
        );
        close(
            b.get("Internal duct").unwrap(),
            1.735 * (2.0f64 * 12.0 * 3.0 * 20.0 * 1.33 * 1.5).powf(0.7331),
        );
        close(
            b.get("Variable-geometry ramps").unwrap(),
            4.079 * (2.0f64 * 5.0 * 3.0 * 1.0).powf(1.201),
        );
        close(b.get("Inlet spike").unwrap(), 15.65 * 18.0);
        assert_eq!(k_te(4.0), 1.2);
        assert_eq!(k_m(1.39), 1.0);
    }

    #[test]
    fn bomber_and_propeller_items() {
        let mut i = transport();
        i.category = Category::Bomber;
        i.s_tot = 400.0;
        i.ejection_seats = true;
        i.survival_kit = true;
        i.n_bunks = 2.0;
        i.propeller = Some(Propeller {
            n_p: 2.0,
            n_bl: 4.0,
            d_p: 12.0,
            hp: 2000.0,
            turboprop: true,
        });
        let b = estimate(&i);
        close(
            b.get("Surface controls").unwrap(),
            1.049 * (400.0f64 * 400.0 * 1e-3).powf(1.21),
        );
        close(
            b.get("Crew seats (ejection)").unwrap(),
            149.12 * 2f64.powf(1.20),
        );
        close(b.get("Crew bunks").unwrap(), 12.18 * 2f64.powf(1.085));
        close(
            b.get("Propellers").unwrap(),
            24.0 * 2.0 * 4f64.powf(0.391) * (12.0f64 * 2000.0 * 1e-3).powf(0.782),
        );
        close(
            b.get("Propeller controls").unwrap(),
            0.322 * 4f64.powf(0.589) * (2.0f64 * 12.0 * 2000.0 * 1e-3).powf(1.178),
        );
    }

    fn utility() -> LightUtilityInputs {
        LightUtilityInputs {
            w_to: 3000.0,
            n_ult: 5.7,
            aspect_ratio: 7.5,
            sweep_quarter: 0.0,
            s_w: 175.0,
            taper: 0.6,
            t_c: 0.14,
            v_e: 150.0,
            length: 26.0,
            width: 4.0,
            depth: 4.5,
            s_h: 35.0,
            l_tail: 14.0,
            b_h: 11.0,
            t_hr_in: 3.0,
            s_v: 20.0,
            b_v: 4.5,
            t_vr_in: 3.0,
            l_lg_in: 40.0,
            w_land: 2800.0,
            n_land: 5.7,
            n_e: 1.0,
            w_eng: 400.0,
            fuel_gal: 60.0,
            int_tanks: 0.0,
            n_tanks: 2.0,
            powered_controls: false,
            n_crew: 1.0,
            n_pass: 3.0,
            q: 60.0,
            w_au: 50.0,
            pressurised: false,
            p_c: 0.0,
            air_conditioned: false,
            m_e: 0.25,
        }
    }

    #[test]
    fn light_utility_structure() {
        let i = utility();
        let b = estimate_light_utility(&i);
        let wn: f64 = 3000.0 * 5.7 / 1e5;
        let wing = 96.948
            * (wn.powf(0.65)
                * 7.5f64.powf(0.57)
                * 1.75f64.powf(0.61)
                * (1.6f64 / 0.28).powf(0.36)
                * 1.3f64.powf(0.5))
            .powf(0.993);
        close(b.get("Wing").unwrap(), wing);
        let fus =
            200.0 * (wn.powf(0.286) * 2.6f64.powf(0.857) * 0.85 * 1.5f64.powf(0.338)).powf(1.1);
        close(b.get("Fuselage").unwrap(), fus);
        let ht = 127.0
            * (wn.powf(0.87) * 0.35f64.powf(1.2) * 1.4f64.powf(0.483) * (11.0f64 / 3.0).powf(0.5))
                .powf(0.458);
        close(b.get("Horizontal tail").unwrap(), ht);
        close(
            b.get("Vertical tail").unwrap(),
            98.5 * wn.powf(0.87) * 0.2f64.powf(1.2) * 1.5f64.powf(0.5),
        );
        close(
            b.get("Landing gear").unwrap(),
            0.054 * 40f64.powf(0.501) * (2800.0f64 * 5.7).powf(0.684),
        );
        close(
            b.get("Installed propulsion units").unwrap(),
            2.575 * 400f64.powf(0.922),
        );
        close(
            b.get("Surface controls").unwrap(),
            1.066 * 3000f64.powf(0.626),
        );
    }

    #[test]
    fn light_utility_systems() {
        let mut i = utility();
        i.powered_controls = true;
        i.air_conditioned = true;
        i.pressurised = true;
        i.p_c = 4.0;
        let b = estimate_light_utility(&i);
        let fs = 2.49 * (60f64.powf(0.6) * 1.0 * 2f64.powf(0.2) * 1.0).powf(1.21);
        close(b.get("Fuel system").unwrap(), fs);
        let tron = 2.117 * 50f64.powf(0.933);
        close(b.get("Avionics (installed)").unwrap(), tron);
        close(
            b.get("Electrical").unwrap(),
            426.0 * ((fs + tron) / 1000.0).powf(0.51),
        );
        close(b.get("Surface controls").unwrap(), 1.08 * 3000f64.powf(0.7));
        close(b.get("Crew seats").unwrap(), 34.5 * 60f64.powf(0.25));
        close(
            b.get("Air conditioning and anti-icing").unwrap(),
            0.265 * 3000f64.powf(0.52) * 4f64.powf(0.68) * tron.powf(0.17) * 0.25f64.powf(0.08),
        );
        close(
            b.get("Cabin windows").unwrap(),
            109.33 * (3.0f64 * 5.0 * 1e-2).powf(0.505),
        );
    }
}
