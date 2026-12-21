use crate::kit::*;
use crate::kit_sweep::*;
use std::f64::consts::FRAC_1_SQRT_2;

/// The weighted spline turned a whole turn, written as the surface it sweeps: the tensor product
/// of the spline (along v) and the rational quadratic circle about the z axis (along u), one
/// closed NURBS face with a pole at each end (scx's `nurbs_solid`). scx's revolve takes planar
/// segments, which have no rational kind.
pub fn build() -> R<Brep> {
    let h = FRAC_1_SQRT_2;
    let meridian = [([0.0, -10.0], 1.0), ([6.0, -10.0], h), ([6.0, 0.0], 1.0), ([6.0, 10.0], h), ([0.0, 10.0], 1.0)];
    let round = [
        ([1.0, 0.0], 1.0), ([1.0, 1.0], h), ([0.0, 1.0], 1.0), ([-1.0, 1.0], h), ([-1.0, 0.0], 1.0),
        ([-1.0, -1.0], h), ([0.0, -1.0], 1.0), ([1.0, -1.0], h), ([1.0, 0.0], 1.0),
    ];
    let net: Vec<Vec<[f64; 3]>> =
        round.iter().map(|(c, _)| meridian.iter().map(|(m, _)| [m[0] * c[0], m[0] * c[1], m[1]]).collect()).collect();
    let w: Vec<Vec<f64>> = round.iter().map(|(_, wc)| meridian.iter().map(|(_, wm)| wc * wm).collect()).collect();
    let ku = knots(2, &[0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0])?;
    let kv = knots(2, &[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0])?;
    Ok(made(|cx| Ok(scx_make::nurbs_solid(surface(ku, kv, &net, Some(&w))?, cx)?))?.body)
}
