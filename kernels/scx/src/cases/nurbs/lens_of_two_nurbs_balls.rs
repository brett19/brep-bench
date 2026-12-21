use crate::kit::*;
use crate::kit_sweep::*;
use std::f64::consts::FRAC_1_SQRT_2;

/// The standard biquadratic NURBS ball of radius 5 about `c`: one closed face (scx's
/// `nurbs_solid`).
pub fn nurbs_ball(c: [f64; 3], r: f64) -> R<Brep> {
    let h = FRAC_1_SQRT_2;
    let round = [
        ([1.0, 0.0], 1.0), ([1.0, 1.0], h), ([0.0, 1.0], 1.0), ([-1.0, 1.0], h), ([-1.0, 0.0], 1.0),
        ([-1.0, -1.0], h), ([0.0, -1.0], 1.0), ([1.0, -1.0], h), ([1.0, 0.0], 1.0),
    ];
    let meridian = [([0.0, -r], 1.0), ([r, -r], h), ([r, 0.0], 1.0), ([r, r], h), ([0.0, r], 1.0)];
    let net: Vec<Vec<[f64; 3]>> = round
        .iter()
        .map(|(q, _)| meridian.iter().map(|(m, _)| [c[0] + m[0] * q[0], c[1] + m[0] * q[1], c[2] + m[1]]).collect())
        .collect();
    let w: Vec<Vec<f64>> = round.iter().map(|(_, a)| meridian.iter().map(|(_, b)| a * b).collect()).collect();
    let ku = knots(2, &[0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0])?;
    let kv = knots(2, &[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0])?;
    Ok(made(|cx| Ok(scx_make::nurbs_solid(surface(ku, kv, &net, Some(&w))?, cx)?))?.body)
}

pub fn build() -> R<Brep> {
    common(&nurbs_ball([-3.0, 0.0, 0.0], 5.0)?, &nurbs_ball([3.0, 0.0, 0.0], 5.0)?)
}
