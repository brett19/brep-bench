use crate::kit::*;
use crate::kit_sweep::*;

/// The block under the part 11/20 ≤ u, v ≤ 1 of the pinched bicubic patch, less everything where
/// −x + y + z/10 > 13/250: a block whose floor lies in that plane, reaching past the block.
pub fn build() -> R<Brep> {
    let xs = [-1.0, 1.0, -1.0, 1.0];
    let ss = [-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0];
    let net: Vec<Vec<[f64; 3]>> = (0..4).map(|i| (0..4).map(|j| [xs[i], xs[j], 0.5 + ss[i] * ss[j]]).collect()).collect();
    let s = surface(bezier_knots(3)?, bezier_knots(3)?, &net, None)?;
    let a = super::cuspidal_patch_sliced_through_its_cusp::block(s, 0.55, 0.55)?;
    // the plane through (0, 13/250, 0) with normal (−1, 1, 1/10); the block reaches along +normal
    let n = [-1.0, 1.0, 0.1];
    let o = [0.0, 13.0 / 250.0, 0.0];
    let f = frame(o, n, [1.0, 1.0, 0.0])?;
    let moved = [o[0] - 5.0 * f.x().as_vec().x - 5.0 * f.y().as_vec().x, o[1] - 5.0 * f.x().as_vec().y - 5.0 * f.y().as_vec().y, o[2] - 5.0 * f.x().as_vec().z - 5.0 * f.y().as_vec().z];
    let above = block_in(&frame(moved, n, [1.0, 1.0, 0.0])?, [10.0, 10.0, 10.0])?;
    cut(&a, &above)
}
