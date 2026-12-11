//! International Standard Atmosphere, 0 to 32 km.

pub const G0: f64 = 9.80665;
pub const R_AIR: f64 = 287.05287;
pub const GAMMA: f64 = 1.4;
const T0: f64 = 288.15;
const P0: f64 = 101_325.0;
const RHO0: f64 = 1.225;
const LAPSE: f64 = 0.0065;

#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub temperature: f64,
    pub pressure: f64,
    pub density: f64,
    pub sound_speed: f64,
    /// T / T_sl
    pub theta: f64,
    /// p / p_sl
    pub delta: f64,
    /// rho / rho_sl
    pub sigma: f64,
}

/// ISA at geopotential altitude `h` (m). Altitudes outside 0..32 km are clamped.
pub fn isa(h: f64) -> Atmosphere {
    let h = h.clamp(0.0, 32_000.0);
    let t11 = T0 - LAPSE * 11_000.0;
    let p11 = P0 * (t11 / T0).powf(G0 / (LAPSE * R_AIR));
    let (t, p) = if h <= 11_000.0 {
        let t = T0 - LAPSE * h;
        (t, P0 * (t / T0).powf(G0 / (LAPSE * R_AIR)))
    } else if h <= 20_000.0 {
        (t11, p11 * (-G0 * (h - 11_000.0) / (R_AIR * t11)).exp())
    } else {
        let p20 = p11 * (-G0 * 9_000.0 / (R_AIR * t11)).exp();
        let t = t11 + 0.001 * (h - 20_000.0);
        (t, p20 * (t / t11).powf(-G0 / (0.001 * R_AIR)))
    };
    let rho = p / (R_AIR * t);
    Atmosphere {
        temperature: t,
        pressure: p,
        density: rho,
        sound_speed: (GAMMA * R_AIR * t).sqrt(),
        theta: t / T0,
        delta: p / P0,
        sigma: rho / RHO0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sea_level_and_tropopause() {
        let a = isa(0.0);
        assert!((a.density - 1.225).abs() < 1e-3);
        assert!((a.sound_speed - 340.29).abs() < 0.05);
        let b = isa(11_000.0);
        assert!((b.pressure - 22_632.0).abs() < 10.0);
        assert!((b.density - 0.3639).abs() < 2e-3);
        let c = isa(20_000.0);
        assert!((c.pressure - 5_474.9).abs() < 10.0);
    }
}
