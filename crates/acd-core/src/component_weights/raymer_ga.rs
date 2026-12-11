//! Raymer general-aviation component weights, section 15.3.3, Eqs. 15.46 to 15.59.
//! British units, results in pounds. Symbols follow the book's "Weights Equations Terminology".

use super::{Buildup, Group};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    /// Trapezoidal wing area `Sw` (ft2).
    pub sw: f64,
    /// Weight of fuel in the wing `Wfw` (lb); 0 ignores that term.
    #[serde(default)]
    pub w_fw: f64,
    /// Wing aspect ratio `A`.
    pub aspect_ratio: f64,
    /// Wing sweep at 25 percent chord `Lambda` (rad).
    #[serde(default)]
    pub sweep: f64,
    /// Cruise dynamic pressure `q` (lb/ft2).
    pub q: f64,
    /// Wing taper ratio `lambda`.
    pub taper: f64,
    /// Wing thickness to chord `t/c`.
    pub t_c: f64,
    /// Ultimate load factor `Nz` (1.5 times limit).
    pub n_z: f64,
    /// Flight design gross weight `Wdg` (lb).
    pub w_dg: f64,
    // Horizontal tail
    pub s_ht: f64,
    pub t_c_ht: f64,
    pub sweep_ht: f64,
    pub aspect_ratio_ht: f64,
    pub taper_ht: f64,
    // Vertical tail
    pub s_vt: f64,
    pub t_c_vt: f64,
    pub sweep_vt: f64,
    pub aspect_ratio_vt: f64,
    pub taper_vt: f64,
    /// `Ht/Hv`: 0 conventional tail, 1 T-tail.
    #[serde(default)]
    pub ht_over_hv: f64,
    // Fuselage
    /// Fuselage wetted area `Sf` (ft2).
    pub s_f: f64,
    /// Tail length, wing quarter-MAC to tail quarter-MAC `Lt` (ft).
    pub l_t: f64,
    /// Fuselage length over depth `L/D`.
    pub l_over_d: f64,
    /// Pressurization penalty `Wpress` (lb), `11.9 (Vpr Pdelta)^0.271`; 0 if unpressurised.
    #[serde(default)]
    pub w_press: f64,
    // Landing gear
    /// Ultimate landing load factor `Nl` (gear load factor times 1.5).
    pub n_l: f64,
    /// Landing design gross weight `Wl` (lb).
    pub w_l: f64,
    /// Extended main gear length `Lm` (in).
    pub l_m: f64,
    /// Extended nose gear length `Ln` (in).
    pub l_n: f64,
    #[serde(default = "yes")]
    pub retractable: bool,
    // Propulsion
    /// Weight of one engine `Wen` (lb).
    pub w_en: f64,
    pub n_en: f64,
    /// Total fuel volume `Vt` (gal), integral tank volume `Vi` (gal), number of tanks `Nt`.
    pub v_t: f64,
    pub v_i: f64,
    pub n_t: f64,
    // Systems and equipment
    /// Fuselage structural length `L` (ft) and wing span `Bw` (ft) for the flight-control weight.
    pub length: f64,
    pub span: f64,
    /// Design maximum Mach number `M`.
    pub mach: f64,
    /// Hydraulics constant `Kh` (0.05 low subsonic, 0.11 medium, 0.013 light plane brakes only).
    pub k_h: f64,
    /// Uninstalled avionics weight `Wuav` (lb).
    pub w_uav: f64,
    /// Persons onboard `Np`.
    pub n_p: f64,
}

fn yes() -> bool {
    true
}

pub fn estimate(i: &Inputs) -> Buildup {
    let mut b = Buildup::new("Raymer general aviation (Eqs. 15.46-15.59)");
    let cos = |a: f64| a.cos();
    let nw = i.n_z * i.w_dg;

    // Eq. 15.46 wing; the Wfw term is ignored when there is no wing fuel.
    let fw = if i.w_fw > 0.0 {
        i.w_fw.powf(0.0035)
    } else {
        1.0
    };
    let wing = 0.036
        * i.sw.powf(0.758)
        * fw
        * (i.aspect_ratio / cos(i.sweep).powi(2)).powf(0.6)
        * i.q.powf(0.006)
        * i.taper.powf(0.04)
        * (100.0 * i.t_c / cos(i.sweep)).powf(-0.3)
        * nw.powf(0.49);
    b.push("Wing", Group::Structure, wing, "Raymer Eq. 15.46");

    // Eq. 15.47 horizontal tail.
    let ht = 0.016
        * nw.powf(0.414)
        * i.q.powf(0.168)
        * i.s_ht.powf(0.896)
        * (100.0 * i.t_c_ht / cos(i.sweep_ht)).powf(-0.12)
        * (i.aspect_ratio_ht / cos(i.sweep_ht).powi(2)).powf(0.043)
        * i.taper_ht.powf(-0.02);
    b.push("Horizontal tail", Group::Structure, ht, "Raymer Eq. 15.47");

    // Eq. 15.48 vertical tail; taper below 0.2 is taken as 0.2.
    let lam_vt = i.taper_vt.max(0.2);
    let vt = 0.073
        * (1.0 + 0.2 * i.ht_over_hv)
        * nw.powf(0.376)
        * i.q.powf(0.122)
        * i.s_vt.powf(0.873)
        * (100.0 * i.t_c_vt / cos(i.sweep_vt)).powf(-0.49)
        * (i.aspect_ratio_vt / cos(i.sweep_vt).powi(2)).powf(0.357)
        * lam_vt.powf(0.039);
    b.push("Vertical tail", Group::Structure, vt, "Raymer Eq. 15.48");

    // Eq. 15.49 fuselage.
    let fus = 0.052
        * i.s_f.powf(1.086)
        * nw.powf(0.177)
        * i.l_t.powf(-0.051)
        * i.l_over_d.powf(-0.072)
        * i.q.powf(0.241)
        + i.w_press;
    b.push("Fuselage", Group::Structure, fus, "Raymer Eq. 15.49");

    // Eqs. 15.50, 15.51 landing gear; non-retractable gear is 1.4 percent of TOGW lighter in total.
    let nlwl = i.n_l * i.w_l;
    let main = 0.095 * nlwl.powf(0.768) * (i.l_m / 12.0).powf(0.409);
    let nose = 0.125 * nlwl.powf(0.566) * (i.l_n / 12.0).powf(0.845);
    let credit = if i.retractable { 0.0 } else { 0.014 * i.w_dg };
    b.push(
        "Main landing gear",
        Group::Structure,
        main,
        "Raymer Eq. 15.50",
    );
    b.push(
        "Nose landing gear",
        Group::Structure,
        nose - credit,
        "Raymer Eq. 15.51 (nonretractable credit applied here)",
    );

    // Eq. 15.52 installed engine, including propeller and mounts.
    b.push(
        "Installed engines",
        Group::Propulsion,
        2.575 * i.w_en.powf(0.922) * i.n_en,
        "Raymer Eq. 15.52",
    );

    // Eq. 15.53 fuel system.
    let fuel_sys = 2.49
        * i.v_t.powf(0.726)
        * (1.0 / (1.0 + i.v_i / i.v_t)).powf(0.363)
        * i.n_t.powf(0.242)
        * i.n_en.powf(0.157);
    b.push(
        "Fuel system",
        Group::Propulsion,
        fuel_sys,
        "Raymer Eq. 15.53",
    );

    // Eq. 15.54 flight controls.
    let fc = 0.053 * i.length.powf(1.536) * i.span.powf(0.371) * (nw * 1e-4).powf(0.80);
    b.push("Flight controls", Group::Systems, fc, "Raymer Eq. 15.54");

    // Eq. 15.55 hydraulics.
    b.push(
        "Hydraulics",
        Group::Systems,
        i.k_h * i.w_dg.powf(0.8) * i.mach.powf(0.5),
        "Raymer Eq. 15.55",
    );

    // Eq. 15.57 avionics, 15.56 electrical.
    let avionics = 2.117 * i.w_uav.powf(0.933);
    b.push("Avionics", Group::Equipment, avionics, "Raymer Eq. 15.57");
    b.push(
        "Electrical",
        Group::Systems,
        12.57 * (fuel_sys + avionics).powf(0.51),
        "Raymer Eq. 15.56",
    );

    // Eq. 15.58 air conditioning and anti-ice.
    let ac = 0.265 * i.w_dg.powf(0.52) * i.n_p.powf(0.68) * avionics.powf(0.17) * i.mach.powf(0.08);
    b.push(
        "Air conditioning and anti-ice",
        Group::Equipment,
        ac,
        "Raymer Eq. 15.58",
    );

    // Eq. 15.59 furnishings.
    b.push(
        "Furnishings",
        Group::Equipment,
        0.0582 * i.w_dg - 65.0,
        "Raymer Eq. 15.59",
    );
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Cessna-172-class light airplane; only used for order of magnitude and arithmetic checks.
    fn light() -> Inputs {
        Inputs {
            sw: 174.0,
            w_fw: 0.0,
            aspect_ratio: 7.5,
            sweep: 0.0,
            q: 25.0,
            taper: 0.7,
            t_c: 0.12,
            n_z: 5.7,
            w_dg: 2400.0,
            s_ht: 21.0,
            t_c_ht: 0.09,
            sweep_ht: 0.0,
            aspect_ratio_ht: 4.0,
            taper_ht: 0.7,
            s_vt: 11.0,
            t_c_vt: 0.09,
            sweep_vt: 0.3,
            aspect_ratio_vt: 1.5,
            taper_vt: 0.5,
            ht_over_hv: 0.0,
            s_f: 330.0,
            l_t: 16.0,
            l_over_d: 7.0,
            w_press: 0.0,
            n_l: 4.5,
            w_l: 2400.0,
            l_m: 25.0,
            l_n: 22.0,
            retractable: false,
            w_en: 270.0,
            n_en: 1.0,
            v_t: 56.0,
            v_i: 56.0,
            n_t: 2.0,
            length: 27.0,
            span: 36.0,
            mach: 0.18,
            k_h: 0.013,
            w_uav: 80.0,
            n_p: 4.0,
        }
    }

    #[test]
    fn wing_matches_hand_calculation() {
        let i = light();
        // 0.036 * 174^0.758 * 7.5^0.6 * 25^0.006 * 0.7^0.04 * 12^-0.3 * (5.7*2400)^0.49
        let want = 0.036
            * 174f64.powf(0.758)
            * 7.5f64.powf(0.6)
            * 25f64.powf(0.006)
            * 0.7f64.powf(0.04)
            * 12f64.powf(-0.3)
            * (5.7f64 * 2400.0).powf(0.49);
        let got = estimate(&i).get("Wing").unwrap();
        assert!((got - want).abs() < 1e-9);
        assert!(got > 150.0 && got < 450.0, "{got}");
    }

    #[test]
    fn whole_airplane_is_plausible_and_nonretractable_credit_applies() {
        let b = estimate(&light());
        assert!(
            b.total_lb() > 1000.0 && b.total_lb() < 2000.0,
            "{}",
            b.total_lb()
        );
        let mut r = light();
        r.retractable = true;
        let br = estimate(&r);
        let d = br.get("Nose landing gear").unwrap() - b.get("Nose landing gear").unwrap();
        assert!((d - 0.014 * 2400.0).abs() < 1e-9);
    }

    #[test]
    fn vertical_tail_taper_floor_is_0_2() {
        let mut a = light();
        a.taper_vt = 0.05;
        let mut c = light();
        c.taper_vt = 0.2;
        assert_eq!(
            estimate(&a).get("Vertical tail"),
            estimate(&c).get("Vertical tail")
        );
    }
}
