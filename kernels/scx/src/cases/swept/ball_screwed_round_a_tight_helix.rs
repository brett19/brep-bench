use crate::kit::*;
use crate::kit_swept::*;

/// The ball of radius 2 about (1.5, 0, 0) screwed two whole turns about z at 3 a turn.
pub fn build() -> R<Brep> {
    swept(&ball([1.5, 0.0, 0.0], 2.0)?, screw([0.0; 3], UP, 720.0, 3.0))
}
