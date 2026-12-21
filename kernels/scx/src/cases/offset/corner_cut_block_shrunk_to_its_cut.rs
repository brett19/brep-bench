use crate::kit::*;
use crate::kit_misc::beyond;
use crate::kit_offset::*;

/// The block with its corner at the origin cut off by the plane x/12 + y/8 + z/4 = 1, shrunk by 6,
/// until the cut closes to a point.
pub fn build() -> R<Brep> {
    let corner = beyond([12.0, 0.0, 0.0], [-2.0, -3.0, -6.0], [3.0, -2.0, 0.0], 60.0)?;
    let block = cut(&boxed([0.0; 3], [30.0, 20.0, 16.0])?, &corner)?;
    grow_round(&block, -6.0)
}
