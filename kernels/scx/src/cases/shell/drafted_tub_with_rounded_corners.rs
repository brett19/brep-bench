use crate::kit::*;
use crate::kit_shell::*;

/// The block on the rectangle 40 by 30, its upright edges rounded to 5, 15 tall, its sides (the
/// planes and the corners' cylinders) drafted 5 degrees outward about the floor, shelled 2 inward
/// open at its top.
pub fn build() -> R<Brep> {
    let b = prism_of(
        rounded(&[([-20.0, -15.0], 5.0), ([20.0, -15.0], 5.0), ([20.0, 15.0], 5.0), ([-20.0, 15.0], 5.0)]),
        0.0,
        15.0,
    )?;
    let k = 5.0 * std::f64::consts::FRAC_1_SQRT_2;
    let sides = [
        [0.0, -15.0, 7.5],
        [20.0, 0.0, 7.5],
        [0.0, 15.0, 7.5],
        [-20.0, 0.0, 7.5],
        [15.0 + k, 10.0 + k, 7.5],
        [-15.0 - k, 10.0 + k, 7.5],
        [-15.0 - k, -10.0 - k, 7.5],
        [15.0 + k, -10.0 - k, 7.5],
    ];
    let tub = draft(&b, &sides, 0.0, -5.0, false)?;
    shell(&tub, &[[0.0, 0.0, 15.0]], -2.0, Join::Extend)
}
