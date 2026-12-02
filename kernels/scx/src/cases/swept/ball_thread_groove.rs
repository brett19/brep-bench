use crate::kit::*;
use crate::kit_swept::*;

/// The ball of radius 1 about (5, 0, -2) screwed six whole turns about z at 4 a turn, cut from
/// the rod.
pub fn build() -> R<Brep> {
    let groove = swept(&ball([5.0, 0.0, -2.0], 1.0)?, screw([0.0; 3], UP, 2160.0, 4.0))?;
    cut_big(&rod()?, &groove)
}
