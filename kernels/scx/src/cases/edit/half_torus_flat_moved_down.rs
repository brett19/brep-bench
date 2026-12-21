use crate::kit::*;
use crate::kit_edit::*;

/// The upper half of the torus (radii 10 and 4) about z, its flat face moved 2 down along -z.
pub fn build() -> R<Brep> {
    let half = turned(vec![ln([6.0, 0.0], [14.0, 0.0]), arc([10.0, 0.0], [14.0, 0.0], [6.0, 0.0], true)])?;
    move_at(&half, &[rz(10.0, 0.0)], translate([0.0, 0.0, -2.0]))
}
