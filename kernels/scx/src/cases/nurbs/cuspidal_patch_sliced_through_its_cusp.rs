use crate::kit::*;
use crate::kit_sweep::*;

/// The patch, degree 3 in u and 1 in v, on control points (xᵢ, j, zᵢ + j/10).
pub fn patch(xs: &[f64], zs: &[f64]) -> R<NurbsSurface<3>> {
    let net: Vec<Vec<[f64; 3]>> =
        xs.iter().zip(zs).map(|(&x, &z)| (0..2).map(|j| [x, j as f64, z + j as f64 / 10.0]).collect()).collect();
    surface(bezier_knots(xs.len() - 1)?, bezier_knots(1)?, &net, None)
}

/// The block under the patch cut down to `u` from `u0` to 1 (scx-nurbs-surface's `restrict`, as
/// the case allows), its sides and floor stitched to it.
pub fn block(s: NurbsSurface<3>, u0: f64, v0: f64) -> R<Brep> {
    let part = scx_num::extent2d::Extent2d::from_bounds(u0, v0, 1.0, 1.0).ok_or_else(|| Refusal("box".into()))?;
    block_under(s.restrict(&part)?)
}

/// As [`block`], made by putting the top face of a box on the patch (`block_replaced`): for a
/// patch of degree 4, whose edges no planar segment draws and whose ruled sides scx's stitch does
/// not join to it.
pub fn block_by_replacing(s: NurbsSurface<3>, u0: f64, v0: f64) -> R<Brep> {
    let part = scx_num::extent2d::Extent2d::from_bounds(u0, v0, 1.0, 1.0).ok_or_else(|| Refusal("box".into()))?;
    block_replaced(s.restrict(&part)?)
}

/// The block under the part 11/20 ≤ u ≤ 1, less everything above the plane z = 11y/10: a block
/// whose floor lies in that plane, reaching past the block on every other side.
pub fn build() -> R<Brep> {
    let a = block(patch(&[1.0, -1.0 / 3.0, -1.0 / 3.0, 1.0], &[-0.5, 1.5, -0.5, 1.5])?, 0.55, 0.0)?;
    let above = block_in(&frame([-1.0, -1.0, -1.1], [0.0, -1.1, 1.0], [1.0, 0.0, 0.0])?, [3.0, 4.0, 5.0])?;
    cut(&a, &above)
}
