use crate::kit::*;
use crate::kit_edit::*;

/// The L block is its side section extruded along y.
pub fn build() -> R<Brep> {
    let l = xz_prism(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [15.0, 10.0], [15.0, 30.0], [0.0, 30.0]], 0.0, 20.0)?;
    move_at(&l, &[[15.0, 10.0, 20.0]], translate([10.0, 0.0, 0.0]))
}
