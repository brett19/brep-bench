use crate::kit::*;
use crate::kit_edit::*;

/// scx's `move_faces` does not reblend (it refuses to tear a round from the back it is tangent
/// to), so the move is made as scx says to: the round removed, the top moved, the edge rounded again.
pub fn build() -> R<Brep> {
    let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let block = boxed([0.0; 3], [40.0, 30.0, 10.0])?;
    let block = fillet(&block, edges_at(&block, &[[20.0, 30.0, 10.0]]), 3.0)?;
    let block = delete_at(&block, &[[20.0, 27.0 + 3.0 * r2, 7.0 + 3.0 * r2]])?;
    let block = move_at(&block, &[[10.0, 10.0, 10.0]], translate([0.0, 0.0, 6.0]))?;
    fillet(&block, edges_at(&block, &[[20.0, 30.0, 16.0]]), 3.0)
}
