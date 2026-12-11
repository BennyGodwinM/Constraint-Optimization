//! Raymer fighter/attack component weights, section 15.3.1, Eqs. 15.1 to 15.24.
//! British units, results in pounds. Symbols follow the book's terminology list.
//!
//! Note on Eq. 15.1: the 6th edition prints `(t/c)_root` with no exponent. The exponent used
//! here, `-0.4`, is the one printed on the same term of the transport wing, Eq. 15.25.

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

/// Exponent of `(t/c)_root` in Eq. 15.1 (not printed in the 6th edition; see module docs).
pub const WING_TC_EXPONENT: f64 = -0.4;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    /// Flight design gross weight `Wdg` (lb) and ultimate load factor `Nz`.
    pub w_dg: f64,
    pub n_z: f64,
    // Wing
    /// 0.768 for a delta wing, else 1.0 (`Kdw`) and 1.19 for variable sweep, else 1.0 (`Kvs`).
    #[serde(default = "one")]
    pub k_dw: f64,
    #[serde(default = "one")]
    pub k_vs: f64,
    pub sw: f64,
    pub aspect_ratio: f64,
    pub t_c_root: f64,
    pub taper: f64,
    /// Sweep at 25 percent MAC (rad).
    pub sweep: f64,
    /// Wing-mounted control surface area `Scsw` (ft2, includes flaps).
    pub s_csw: f64,
    // Horizontal tail
    /// Fuselage width at the horizontal tail intersection `Fw` and tail span `Bh` (ft).
    pub f_w: f64,
    pub b_h: f64,
    pub s_ht: f64,
    // Vertical tail
    /// 1.047 for a rolling horizontal tail, else 1.0 (`Krht`).
    #[serde(default = "one")]
    pub k_rht: f64,
    #[serde(default)]
    pub ht_over_hv: f64,
    pub mach: f64,
    /// Tail length `Lt` (ft).
    pub l_t: f64,
    pub s_r: f64,
    pub s_vt: f64,
    pub aspect_ratio_vt: f64,
    pub taper_vt: f64,
    pub sweep_vt: f64,
    // Fuselage
    /// 0.774 for delta-wing aircraft, else 1.0 (`Kdwf`).
    #[serde(default = "one")]
    pub k_dwf: f64,
    /// Structural length `L`, depth `D` and width `W` (ft).
    pub length: f64,
    pub depth: f64,
    pub width: f64,
    // Landing gear
    /// 2.25 for cross-beam gear, else 1.0 (`Kcb`); 0.826 for tripod gear, else 1.0 (`Ktpg`).
    #[serde(default = "one")]
    pub k_cb: f64,
    #[serde(default = "one")]
    pub k_tpg: f64,
    pub w_l: f64,
    pub n_l: f64,
    /// Extended main and nose gear lengths (in), number of nosewheels.
    pub l_m: f64,
    pub l_n: f64,
    pub n_nw: f64,
    // Propulsion
    pub n_en: f64,
    /// Weight of one engine `Wen` (lb) and total engine thrust `T` (lb), thrust per engine `Te`.
    pub w_en: f64,
    pub thrust: f64,
    pub thrust_per_engine: f64,
    /// Firewall surface area `Sfw` (ft2).
    pub s_fw: f64,
    /// Air induction: `Kvg` (1.62 variable geometry, else 1.0), `Ld`, `Ls` (ft), `Kd` duct constant,
    /// engine diameter `De` (ft).
    #[serde(default = "one")]
    pub k_vg: f64,
    pub l_d: f64,
    pub l_s: f64,
    pub k_d: f64,
    pub d_e: f64,
    /// Tailpipe length `Ltp`, cooling shroud length `Lsh` (ft); engine-to-cockpit routing `Lec` (ft).
    pub l_tp: f64,
    pub l_sh: f64,
    pub l_ec: f64,
    // Fuel system
    /// Total, integral and self-sealing tank volumes (gal), number of tanks, and SFC (lb/hr/lb).
    pub v_t: f64,
    pub v_i: f64,
    pub v_p: f64,
    pub n_t: f64,
    pub sfc: f64,
    // Systems
    /// Total control surface area `Scs` (ft2).
    pub s_cs: f64,
    /// Number of flight control systems `Ns`, crew `Nc`.
    pub n_s: f64,
    pub n_c: f64,
    /// Crew equivalents `Nci` (1.0 single pilot, 1.2 pilot and backseater, 2.0 two pilots).
    pub n_ci: f64,
    /// `Kvsh` 1.425 for variable sweep, else 1.0; hydraulic utility functions `Nu` (5 to 15).
    #[serde(default = "one")]
    pub k_vsh: f64,
    pub n_u: f64,
    /// `Kmc` 1.45 if mission completion required after failure, else 1.0; `Rkva`; `La`; `Ngen`.
    #[serde(default = "one")]
    pub k_mc: f64,
    pub r_kva: f64,
    pub l_a: f64,
    pub n_gen: f64,
    /// Uninstalled avionics weight (lb).
    pub w_uav: f64,
}

fn one() -> f64 {
    1.0
}

pub fn estimate(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Raymer fighter/attack (Eqs. 15.1-15.24)");
    let nz_w = i.w_dg * i.n_z;

    // 15.1 wing
    let wing = 0.0103
        * i.k_dw
        * i.k_vs
        * nz_w.powf(0.5)
        * i.sw.powf(0.622)
        * i.aspect_ratio.powf(0.785)
        * i.t_c_root.powf(WING_TC_EXPONENT)
        * (1.0 + i.taper).powf(0.05)
        * i.sweep.cos().powf(-1.0)
        * i.s_csw.powf(0.04);
    b.push("Wing", Group::Structure, wing, "Raymer Eq. 15.1");

    // 15.2 horizontal tail
    let ht =
        3.316 * (1.0 + i.f_w / i.b_h).powf(-2.0) * (nz_w / 1000.0).powf(0.260) * i.s_ht.powf(0.806);
    b.push("Horizontal tail", Group::Structure, ht, "Raymer Eq. 15.2");

    // 15.3 vertical tail
    let vt = 0.452
        * i.k_rht
        * (1.0 + i.ht_over_hv).powf(0.5)
        * nz_w.powf(0.488)
        * i.s_vt.powf(0.718)
        * i.mach.powf(0.341)
        * i.l_t.powf(-1.0)
        * (1.0 + i.s_r / i.s_vt).powf(0.348)
        * i.aspect_ratio_vt.powf(0.223)
        * (1.0 + i.taper_vt).powf(0.25)
        * i.sweep_vt.cos().powf(-0.323);
    b.push("Vertical tail", Group::Structure, vt, "Raymer Eq. 15.3");

    // 15.4 fuselage
    let fus = 0.499
        * i.k_dwf
        * i.w_dg.powf(0.35)
        * i.n_z.powf(0.25)
        * i.length.powf(0.5)
        * i.depth.powf(0.849)
        * i.width.powf(0.685);
    b.push("Fuselage", Group::Structure, fus, "Raymer Eq. 15.4");

    // 15.5, 15.6 landing gear
    let wn = i.w_l * i.n_l;
    b.push(
        "Main landing gear",
        Group::Structure,
        i.k_cb * i.k_tpg * wn.powf(0.25) * i.l_m.powf(0.973),
        "Raymer Eq. 15.5",
    );
    b.push(
        "Nose landing gear",
        Group::Structure,
        wn.powf(0.290) * i.l_n.powf(0.5) * i.n_nw.powf(0.525),
        "Raymer Eq. 15.6",
    );

    // Bare engines are an input, not an estimate.
    b.push(
        "Engines (bare)",
        Group::Propulsion,
        i.w_en * i.n_en,
        "Input: engine data",
    );
    // 15.7 engine mounts, 15.8 firewall, 15.9 engine section
    b.push(
        "Engine mounts",
        Group::Propulsion,
        0.013 * i.n_en.powf(0.795) * i.thrust.powf(0.579) * i.n_z,
        "Raymer Eq. 15.7",
    );
    b.push(
        "Firewall",
        Group::Propulsion,
        1.13 * i.s_fw,
        "Raymer Eq. 15.8",
    );
    b.push(
        "Engine section",
        Group::Propulsion,
        0.01 * i.w_en.powf(0.717) * i.n_en * i.n_z,
        "Raymer Eq. 15.9",
    );
    // 15.10 air induction; Ls/Ld below 0.25 is taken as 0.25.
    let ls_ld = (i.l_s / i.l_d).max(0.25);
    let air = 13.29
        * i.k_vg
        * i.l_d.powf(0.643)
        * i.k_d.powf(0.182)
        * i.n_en.powf(1.498)
        * ls_ld.powf(-0.373)
        * i.d_e;
    b.push(
        "Air induction system",
        Group::Propulsion,
        air,
        "Raymer Eq. 15.10",
    );
    b.push(
        "Tailpipe",
        Group::Propulsion,
        3.5 * i.d_e * i.l_tp * i.n_en,
        "Raymer Eq. 15.11",
    );
    b.push(
        "Engine cooling",
        Group::Propulsion,
        4.55 * i.d_e * i.l_sh * i.n_en,
        "Raymer Eq. 15.12",
    );
    b.push(
        "Oil cooling",
        Group::Propulsion,
        37.82 * i.n_en.powf(1.023),
        "Raymer Eq. 15.13",
    );
    b.push(
        "Engine controls",
        Group::Propulsion,
        10.5 * i.n_en.powf(1.008) * i.l_ec.powf(0.222),
        "Raymer Eq. 15.14",
    );
    b.push(
        "Starter (pneumatic)",
        Group::Propulsion,
        0.025 * i.thrust_per_engine.powf(0.760) * i.n_en.powf(0.72),
        "Raymer Eq. 15.15",
    );
    // 15.16 fuel system and tanks
    let fuel = 7.45
        * i.v_t.powf(0.47)
        * (1.0 + i.v_i / i.v_t).powf(-0.095)
        * (1.0 + i.v_p / i.v_t)
        * i.n_t.powf(0.066)
        * i.n_en.powf(0.052)
        * (i.thrust * i.sfc / 1000.0).powf(0.249);
    b.push(
        "Fuel system and tanks",
        Group::Propulsion,
        fuel,
        "Raymer Eq. 15.16",
    );

    // 15.17 to 15.24 systems and equipment
    b.push(
        "Flight controls",
        Group::Systems,
        36.28 * i.mach.powf(0.003) * i.s_cs.powf(0.489) * i.n_s.powf(0.484) * i.n_c.powf(0.127),
        "Raymer Eq. 15.17",
    );
    b.push(
        "Instruments",
        Group::Systems,
        8.0 + 36.37 * i.n_en.powf(0.676) * i.n_t.powf(0.237) + 26.4 * (1.0 + i.n_ci).powf(1.356),
        "Raymer Eq. 15.18",
    );
    b.push(
        "Hydraulics",
        Group::Systems,
        37.23 * i.k_vsh * i.n_u.powf(0.664),
        "Raymer Eq. 15.19",
    );
    b.push(
        "Electrical",
        Group::Systems,
        172.2
            * i.k_mc
            * i.r_kva.powf(0.152)
            * i.n_c.powf(0.10)
            * i.l_a.powf(0.10)
            * i.n_gen.powf(0.091),
        "Raymer Eq. 15.20",
    );
    b.push(
        "Avionics",
        Group::Equipment,
        2.117 * i.w_uav.powf(0.933),
        "Raymer Eq. 15.21",
    );
    b.push(
        "Furnishings",
        Group::Equipment,
        217.6 * i.n_c,
        "Raymer Eq. 15.22 (includes seats)",
    );
    b.push(
        "Air conditioning and anti-ice",
        Group::Equipment,
        201.6 * ((i.w_uav + 200.0 * i.n_c) / 1000.0).powf(0.735),
        "Raymer Eq. 15.23",
    );
    b.push(
        "Handling gear",
        Group::Equipment,
        3.2e-4 * i.w_dg,
        "Raymer Eq. 15.24",
    );
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A single-engine, single-seat fighter of about 30,000 lb.
    fn fighter() -> Inputs {
        Inputs {
            w_dg: 28000.0,
            n_z: 13.5,
            k_dw: 1.0,
            k_vs: 1.0,
            sw: 400.0,
            aspect_ratio: 3.2,
            t_c_root: 0.05,
            taper: 0.25,
            sweep: 0.6,
            s_csw: 70.0,
            f_w: 3.0,
            b_h: 14.0,
            s_ht: 80.0,
            k_rht: 1.047,
            ht_over_hv: 0.0,
            mach: 1.8,
            l_t: 17.0,
            s_r: 12.0,
            s_vt: 55.0,
            aspect_ratio_vt: 1.2,
            taper_vt: 0.3,
            sweep_vt: 0.7,
            k_dwf: 1.0,
            length: 50.0,
            depth: 4.5,
            width: 4.0,
            k_cb: 1.0,
            k_tpg: 1.0,
            w_l: 22000.0,
            n_l: 5.0,
            l_m: 40.0,
            l_n: 40.0,
            n_nw: 2.0,
            n_en: 1.0,
            w_en: 3900.0,
            thrust: 29000.0,
            thrust_per_engine: 29000.0,
            s_fw: 50.0,
            k_vg: 1.0,
            l_d: 12.0,
            l_s: 6.0,
            k_d: 1.0,
            d_e: 3.0,
            l_tp: 12.0,
            l_sh: 0.0,
            l_ec: 20.0,
            v_t: 1500.0,
            v_i: 1500.0,
            v_p: 0.0,
            n_t: 6.0,
            sfc: 2.0,
            s_cs: 120.0,
            n_s: 4.0,
            n_c: 1.0,
            n_ci: 1.0,
            k_vsh: 1.0,
            n_u: 10.0,
            k_mc: 1.0,
            r_kva: 120.0,
            l_a: 30.0,
            n_gen: 2.0,
            w_uav: 1200.0,
        }
    }

    #[test]
    fn wing_matches_hand_calculation() {
        let i = fighter();
        let want = 0.0103
            * (28000f64 * 13.5).powf(0.5)
            * 400f64.powf(0.622)
            * 3.2f64.powf(0.785)
            * 0.05f64.powf(-0.4)
            * 1.25f64.powf(0.05)
            / 0.6f64.cos()
            * 70f64.powf(0.04);
        assert!((estimate(&i).get("Wing").unwrap() - want).abs() < 1e-8);
    }

    #[test]
    fn totals_are_plausible_for_a_fighter() {
        let b = estimate(&fighter());
        let total = b.total_lb();
        // An empty weight of 40 to 65 percent of the 28,000 lb design weight.
        assert!(total > 11_000.0 && total < 18_500.0, "{total}");
        let wing = b.get("Wing").unwrap();
        assert!(wing > 2000.0 && wing < 5000.0, "{wing}");
    }

    #[test]
    fn duct_ratio_floor() {
        let mut a = fighter();
        a.l_s = 1.0; // Ls/Ld = 0.083 -> 0.25
        let mut c = fighter();
        c.l_s = 3.0; // exactly 0.25
        assert_eq!(
            estimate(&a).get("Air induction system"),
            estimate(&c).get("Air induction system")
        );
    }
}
