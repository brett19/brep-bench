use crate::kit::*;
use crate::kit_offset::grow_round;
use crate::kit_shell::draft;

/// The block 40 by 30 by 20, its four sides drafted 3 degrees inward about the floor, shrunk by 1/2.
pub fn build() -> R<Brep> {
    let b = boxed([-20.0, -15.0, 0.0], [20.0, 15.0, 20.0])?;
    let sides = [[-20.0, 0.0, 10.0], [20.0, 0.0, 10.0], [0.0, -15.0, 10.0], [0.0, 15.0, 10.0]];
    grow_round(&draft(&b, &sides, 0.0, 3.0, false)?, -0.5)
}
