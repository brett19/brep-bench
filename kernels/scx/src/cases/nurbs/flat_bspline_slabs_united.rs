use crate::kit::*;
use crate::kit_sweep::*;

/// The slab between the patch on (xs[i], ys[j], z) (a Bézier each way) and the plane at `other`:
/// the patch, the flat face at `other` and the four upright sides, stitched.
fn slab(xs: &[f64], ys: &[f64], z: f64, other: f64) -> R<Brep> {
    let net: Vec<Vec<[f64; 3]>> = xs.iter().map(|&x| ys.iter().map(|&y| [x, y, z]).collect()).collect();
    block_to(surface(bezier_knots(xs.len() - 1)?, bezier_knots(ys.len() - 1)?, &net, None)?, other)
}

pub fn build() -> R<Brep> {
    let lower = slab(&[0.0, 2.0, 7.0, 10.0], &[0.0, 4.0, 5.0, 10.0], 4.0, 0.0)?;
    let upper = slab(&[5.0, 12.0, 15.0], &[3.0, 4.0, 13.0], 4.0, 7.0)?;
    union(&lower, &upper)
}
