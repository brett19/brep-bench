use crate::kit::*;
use crate::kit_offset::grow_round;
use crate::kit_shell::draft;

/// The block 24 by 16 by 20, its four sides drafted 15 degrees inward about the floor, shrunk by
/// 4: the top closes to a ridge.
pub fn build() -> R<Brep> {
    let b = boxed([-12.0, -8.0, 0.0], [12.0, 8.0, 20.0])?;
    let sides = [[-12.0, 0.0, 10.0], [12.0, 0.0, 10.0], [0.0, -8.0, 10.0], [0.0, 8.0, 10.0]];
    grow_round(&draft(&b, &sides, 0.0, 15.0, false)?, -4.0)
}
