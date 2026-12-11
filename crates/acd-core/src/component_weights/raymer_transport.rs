//! Raymer cargo/transport component weights, section 15.3.2, Eqs. 15.25 to 15.45.
//! British units, results in pounds. Symbols follow the book's terminology list.

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    pub w_dg: f64,
    pub n_z: f64,
    // Wing
    pub sw: f64,
    pub aspect_ratio: f64,
    pub t_c_root: f64,
    pub taper: f64,
    pub sweep: f64,
    /// Wing-mounted control surface area `Scsw` (ft2, includes flaps).
    pub s_csw: f64,
    // Horizontal tail
    /// 1.143 for a unit (all-moving) tail, else 1.0 (`Kuht`).
    #[serde(default = "one")]
    pub k_uht: f64,
    pub f_w: f64,
    pub b_h: f64,
    pub s_ht: f64,
    /// Tail length `Lt` (ft); `Ky` (pitching radius of gyration, about 0.3 Lt) and `Kz` (about Lt).
    pub l_t: f64,
    pub k_y: f64,
    pub k_z: f64,
    pub sweep_ht: f64,
    pub aspect_ratio_ht: f64,
    /// Elevator area `Se` (ft2).
    pub s_e: f64,
    // Vertical tail
    pub ht_over_hv: f64,
    pub s_vt: f64,
    pub sweep_vt: f64,
    pub aspect_ratio_vt: f64,
    pub t_c_vt_root: f64,
    // Fuselage
    /// 1.0 no cargo door, 1.06 one side door, 1.12 two side doors or aft clamshell, 1.25 both (`Kdoor`).
    #[serde(default = "one")]
    pub k_door: f64,
    /// 1.12 if the main gear is fuselage mounted, else 1.0 (`KLg`).
    #[serde(default = "one")]
    pub k_lg: f64,
    /// Structural length `L` (ft), wing span `Bw` (ft), wetted area `Sf` (ft2), `L/D`.
    pub length: f64,
    pub span: f64,
    pub s_f: f64,
    pub l_over_d: f64,
    // Landing gear
    /// 1.126 kneeling gear, else 1.0 (`Kmp`) and 1.15 kneeling nose gear, else 1.0 (`Knp`).
    #[serde(default = "one")]
    pub k_mp: f64,
    #[serde(default = "one")]
    pub k_np: f64,
    pub w_l: f64,
    pub n_l: f64,
    pub l_m: f64,
    pub l_n: f64,
    pub n_mw: f64,
    pub n_mss: f64,
    pub n_nw: f64,
    /// Stall speed (kt).
    pub v_stall: f64,
    // Propulsion
    pub n_en: f64,
    /// Engine weight each (lb). Engine and contents `Wec = 2.331 Wen^0.901 Kp Ktr` is computed.
    pub w_en: f64,
    /// 1.4 for engine with propeller, else 1.0 (`Kp`); 1.18 for jet with thrust reverser, else 1.0 (`Ktr`).
    #[serde(default = "one")]
    pub k_p: f64,
    #[serde(default = "one")]
    pub k_tr: f64,
    /// 1.017 for pylon-mounted nacelle, else 1.0 (`Kng`); nacelle length, width, wetted area (ft, ft, ft2).
    #[serde(default = "one")]
    pub k_ng: f64,
    pub n_lt: f64,
    pub n_w: f64,
    pub s_n: f64,
    /// Engine-to-cockpit routing distance, total if multi-engine (ft).
    pub l_ec: f64,
    // Fuel
    pub v_t: f64,
    pub v_i: f64,
    pub v_p: f64,
    pub n_t: f64,
    // Systems and equipment
    /// Number of surface-control functions `Nf`, mechanically driven controls `Nm`, total control area `Scs`.
    pub n_f: f64,
    pub n_m: f64,
    pub s_cs: f64,
    /// Yawing moment of inertia `Iyaw` (lb ft2).
    pub i_yaw: f64,
    /// 1.133 reciprocating engine, else 1.0 (`Kr`); 0.793 turboprop, else 1.0 (`Ktp`).
    #[serde(default = "one")]
    pub k_r: f64,
    #[serde(default = "one")]
    pub k_tp: f64,
    /// Crew `Nc`, personnel `Np`, pressurised volume `Vpr` (ft3).
    pub n_c: f64,
    pub n_p: f64,
    pub v_pr: f64,
    /// Fuselage length `Lf` (ft) for instruments and hydraulics (the book's `Lf + Bw`).
    pub l_f: f64,
    pub r_kva: f64,
    pub l_a: f64,
    pub n_gen: f64,
    pub w_uav: f64,
    /// Maximum cargo weight `Wc` (lb) for furnishings.
    pub w_c: f64,
    /// Uninstalled APU weight (lb), 0 if none; cargo floor area for the military handling system (ft2), 0 if none.
    #[serde(default)]
    pub w_apu: f64,
    #[serde(default)]
    pub cargo_floor_area: f64,
}

fn one() -> f64 {
    1.0
}

/// `Kws` of Eq. 15.28.
pub fn k_ws(taper: f64, span: f64, length: f64, sweep: f64) -> f64 {
    0.75 * ((1.0 + 2.0 * taper) / (1.0 + taper)) * (span / length) * sweep.tan()
}

pub fn estimate(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Raymer cargo/transport (Eqs. 15.25-15.45)");
    let nz_w = i.w_dg * i.n_z;

    // 15.25 wing
    let wing = 0.0051
        * nz_w.powf(0.557)
        * i.sw.powf(0.649)
        * i.aspect_ratio.powf(0.5)
        * i.t_c_root.powf(-0.4)
        * (1.0 + i.taper).powf(0.1)
        * i.sweep.cos().powf(-1.0)
        * i.s_csw.powf(0.1);
    b.push("Wing", Group::Structure, wing, "Raymer Eq. 15.25");

    // 15.26 horizontal tail
    let ht = 0.0379
        * i.k_uht
        * (1.0 + i.f_w / i.b_h).powf(-0.25)
        * i.w_dg.powf(0.639)
        * i.n_z.powf(0.10)
        * i.s_ht.powf(0.75)
        * i.l_t.powf(-1.0)
        * i.k_y.powf(0.704)
        * i.sweep_ht.cos().powf(-1.0)
        * i.aspect_ratio_ht.powf(0.166)
        * (1.0 + i.s_e / i.s_ht).powf(0.1);
    b.push("Horizontal tail", Group::Structure, ht, "Raymer Eq. 15.26");

    // 15.27 vertical tail
    let vt = 0.0026
        * (1.0 + i.ht_over_hv).powf(0.225)
        * i.w_dg.powf(0.556)
        * i.n_z.powf(0.536)
        * i.l_t.powf(-0.5)
        * i.s_vt.powf(0.5)
        * i.k_z.powf(0.875)
        * i.sweep_vt.cos().powf(-1.0)
        * i.aspect_ratio_vt.powf(0.35)
        * i.t_c_vt_root.powf(-0.5);
    b.push("Vertical tail", Group::Structure, vt, "Raymer Eq. 15.27");

    // 15.28 fuselage
    let kws = k_ws(i.taper, i.span, i.length, i.sweep);
    let fus = 0.3280
        * i.k_door
        * i.k_lg
        * nz_w.powf(0.5)
        * i.length.powf(0.25)
        * i.s_f.powf(0.302)
        * (1.0 + kws).powf(0.04)
        * i.l_over_d.powf(0.10);
    b.push("Fuselage", Group::Structure, fus, "Raymer Eq. 15.28");

    // 15.29, 15.30 landing gear
    b.push(
        "Main landing gear",
        Group::Structure,
        0.0106
            * i.k_mp
            * i.w_l.powf(0.888)
            * i.n_l.powf(0.25)
            * i.l_m.powf(0.4)
            * i.n_mw.powf(0.321)
            * i.n_mss.powf(-0.5)
            * i.v_stall.powf(0.1),
        "Raymer Eq. 15.29",
    );
    b.push(
        "Nose landing gear",
        Group::Structure,
        0.032 * i.k_np * i.w_l.powf(0.646) * i.n_l.powf(0.2) * i.l_n.powf(0.5) * i.n_nw.powf(0.45),
        "Raymer Eq. 15.30",
    );

    // Bare engines are an input. Wec = 2.331 Wen^0.901 Kp Ktr is "engine and contents" per nacelle.
    b.push(
        "Engines (bare)",
        Group::Propulsion,
        i.w_en * i.n_en,
        "Input: engine data",
    );
    let w_ec = 2.331 * i.w_en.powf(0.901) * i.k_p * i.k_tr;
    // 15.31 nacelle group
    let nac = 0.6724
        * i.k_ng
        * i.n_lt.powf(0.10)
        * i.n_w.powf(0.294)
        * i.n_z.powf(0.119)
        * w_ec.powf(0.611)
        * i.n_en.powf(0.984)
        * i.s_n.powf(0.224);
    b.push(
        "Nacelle group",
        Group::Propulsion,
        nac,
        "Raymer Eq. 15.31 (includes air induction and pylon)",
    );
    b.push(
        "Engine controls",
        Group::Propulsion,
        5.0 * i.n_en + 0.80 * i.l_ec,
        "Raymer Eq. 15.32",
    );
    b.push(
        "Starter (pneumatic)",
        Group::Propulsion,
        49.19 * (i.n_en * i.w_en / 1000.0).powf(0.541),
        "Raymer Eq. 15.33",
    );
    let fuel = 2.405
        * i.v_t.powf(0.606)
        * (1.0 + i.v_i / i.v_t).powf(-1.0)
        * (1.0 + i.v_p / i.v_t)
        * i.n_t.powf(0.5);
    b.push("Fuel system", Group::Propulsion, fuel, "Raymer Eq. 15.34");

    // 15.35 flight controls
    let fc = 145.9
        * i.n_f.powf(0.554)
        * (1.0 + i.n_m / i.n_f).powf(-1.0)
        * i.s_cs.powf(0.20)
        * (i.i_yaw * 1e-6).powf(0.07);
    b.push("Flight controls", Group::Systems, fc, "Raymer Eq. 15.35");
    if i.w_apu > 0.0 {
        b.push(
            "APU (installed)",
            Group::Systems,
            2.2 * i.w_apu,
            "Raymer Eq. 15.36",
        );
    }
    b.push(
        "Instruments",
        Group::Systems,
        4.509 * i.k_r * i.k_tp * i.n_c.powf(0.541) * i.n_en * (i.l_f + i.span).powf(0.5),
        "Raymer Eq. 15.37",
    );
    b.push(
        "Hydraulics",
        Group::Systems,
        0.2673 * i.n_f * (i.l_f + i.span).powf(0.937),
        "Raymer Eq. 15.38",
    );
    b.push(
        "Electrical",
        Group::Systems,
        7.291 * i.r_kva.powf(0.782) * i.l_a.powf(0.346) * i.n_gen.powf(0.10),
        "Raymer Eq. 15.39",
    );
    b.push(
        "Avionics",
        Group::Equipment,
        1.73 * i.w_uav.powf(0.983),
        "Raymer Eq. 15.40",
    );
    b.push(
        "Furnishings",
        Group::Equipment,
        0.0577 * i.n_c.powf(0.1) * i.w_c.powf(0.393) * i.s_f.powf(0.75),
        "Raymer Eq. 15.41 (excludes cargo handling gear and seats)",
    );
    b.push(
        "Air conditioning",
        Group::Equipment,
        62.36 * i.n_p.powf(0.25) * (i.v_pr / 1000.0).powf(0.604) * i.w_uav.powf(0.10),
        "Raymer Eq. 15.42",
    );
    b.push(
        "Anti-ice",
        Group::Equipment,
        0.002 * i.w_dg,
        "Raymer Eq. 15.43",
    );
    b.push(
        "Handling gear",
        Group::Equipment,
        3.0e-4 * i.w_dg,
        "Raymer Eq. 15.44",
    );
    if i.cargo_floor_area > 0.0 {
        b.push(
            "Military cargo handling system",
            Group::Equipment,
            2.4 * i.cargo_floor_area,
            "Raymer Eq. 15.45",
        );
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 150,000 lb twin-jet transport.
    fn transport() -> Inputs {
        Inputs {
            w_dg: 150_000.0,
            n_z: 3.75,
            sw: 1400.0,
            aspect_ratio: 9.5,
            t_c_root: 0.14,
            taper: 0.28,
            sweep: 0.44,
            s_csw: 300.0,
            k_uht: 1.0,
            f_w: 12.0,
            b_h: 40.0,
            s_ht: 330.0,
            l_t: 55.0,
            k_y: 16.5,
            k_z: 55.0,
            sweep_ht: 0.47,
            aspect_ratio_ht: 5.0,
            s_e: 70.0,
            ht_over_hv: 0.0,
            s_vt: 280.0,
            sweep_vt: 0.6,
            aspect_ratio_vt: 1.8,
            t_c_vt_root: 0.10,
            k_door: 1.06,
            k_lg: 1.0,
            length: 120.0,
            span: 115.0,
            s_f: 4500.0,
            l_over_d: 11.0,
            k_mp: 1.0,
            k_np: 1.0,
            w_l: 125_000.0,
            n_l: 4.2,
            l_m: 70.0,
            l_n: 55.0,
            n_mw: 4.0,
            n_mss: 2.0,
            n_nw: 2.0,
            v_stall: 120.0,
            n_en: 2.0,
            w_en: 5000.0,
            k_p: 1.0,
            k_tr: 1.18,
            k_ng: 1.0,
            n_lt: 14.0,
            n_w: 6.0,
            s_n: 320.0,
            l_ec: 60.0,
            v_t: 6500.0,
            v_i: 6500.0,
            v_p: 0.0,
            n_t: 4.0,
            n_f: 6.0,
            n_m: 1.0,
            s_cs: 600.0,
            i_yaw: 1.2e7,
            k_r: 1.0,
            k_tp: 1.0,
            n_c: 2.0,
            n_p: 150.0,
            v_pr: 9000.0,
            l_f: 120.0,
            r_kva: 50.0,
            l_a: 60.0,
            n_gen: 2.0,
            w_uav: 1200.0,
            w_c: 15_000.0,
            w_apu: 0.0,
            cargo_floor_area: 0.0,
        }
    }

    #[test]
    fn wing_matches_hand_calculation() {
        let i = transport();
        let want = 0.0051
            * (150_000f64 * 3.75).powf(0.557)
            * 1400f64.powf(0.649)
            * 9.5f64.sqrt()
            * 0.14f64.powf(-0.4)
            * 1.28f64.powf(0.1)
            / 0.44f64.cos()
            * 300f64.powf(0.1);
        assert!((estimate(&i).get("Wing").unwrap() - want).abs() < 1e-8);
    }

    #[test]
    fn kws_formula() {
        // lambda 0.25, Bw/L 1.0, sweep 45 deg: 0.75 * (1.5/1.25) * 1 * 1 = 0.9
        let k = k_ws(0.25, 100.0, 100.0, std::f64::consts::FRAC_PI_4);
        assert!((k - 0.9).abs() < 1e-12);
    }

    #[test]
    fn plausible_transport_weights() {
        let b = estimate(&transport());
        let wing = b.get("Wing").unwrap();
        assert!(wing > 9_000.0 && wing < 25_000.0, "wing {wing}");
        let total = b.total_lb();
        // Operating-empty fraction of a transport: 40 to 60 percent of design gross weight.
        assert!(total > 50_000.0 && total < 100_000.0, "total {total}");
    }
}
