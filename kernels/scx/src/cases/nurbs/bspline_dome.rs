use crate::kit::*;
use crate::kit_sweep::*;

/// The block under the bicubic B-spline. Its edges have two Bézier pieces each, and scx's stitch
/// neither cuts the patch's edge where a flat side's pieces meet nor joins it to a ruled NURBS
/// side, so the block is a box whose top face is put on the patch by scx's face replacement.
pub fn build() -> R<Brep> {
    let xs = [0.0, 3.0, 7.0, 11.0, 16.0, 20.0];
    let ys = [0.0, 5.0, 10.0, 15.0, 20.0];
    let z = [
        [3.0, 5.0, 6.0, 5.0, 4.0],
        [5.0, 9.0, 11.0, 8.0, 5.0],
        [6.0, 12.0, 15.0, 10.0, 6.0],
        [4.0, 10.0, 18.0, 9.0, 5.0],
        [5.0, 8.0, 9.0, 7.0, 4.0],
        [2.0, 4.0, 5.0, 4.0, 3.0],
    ];
    let net: Vec<Vec<[f64; 3]>> = (0..6).map(|i| (0..5).map(|j| [xs[i], ys[j], z[i][j]]).collect()).collect();
    let ku = knots(3, &[0.0, 0.0, 0.0, 0.0, 0.4, 0.4, 1.0, 1.0, 1.0, 1.0])?;
    let kv = knots(3, &[0.0, 0.0, 0.0, 0.0, 1.0 / 3.0, 1.0, 1.0, 1.0, 1.0])?;
    block_replaced(surface(ku, kv, &net, None)?)
}
