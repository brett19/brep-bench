use crate::kit::*;
use crate::kit_sweep::*;

/// The heights zᵢⱼ of the dome's control points, row i at x = 20i/3, column j at y = 20j/3.
pub const HEIGHTS: [[f64; 4]; 4] =
    [[4.0, 6.0, 7.0, 5.0], [6.0, 14.0, 12.0, 7.0], [5.0, 13.0, 16.0, 8.0], [3.0, 6.0, 8.0, 6.0]];

pub fn dome() -> R<NurbsSurface<3>> {
    let at = |k: usize| 20.0 * k as f64 / 3.0;
    let net: Vec<Vec<[f64; 3]>> = (0..4).map(|i| (0..4).map(|j| [at(i), at(j), HEIGHTS[i][j]]).collect()).collect();
    surface(bezier_knots(3)?, bezier_knots(3)?, &net, None)
}

/// The block under the dome: the patch, the floor and four flat sides, stitched.
pub fn block() -> R<Brep> {
    block_under(dome()?)
}

pub fn build() -> R<Brep> {
    block()
}
