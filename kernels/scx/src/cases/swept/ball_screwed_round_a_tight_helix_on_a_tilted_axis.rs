use crate::kit::*;
use crate::kit_swept::*;

/// The ball of radius 2 about 1.5 u screwed two whole turns about w at 3 a turn.
pub fn build() -> R<Brep> {
    swept(&ball(along([0.0; 3], 1.5, TU), 2.0)?, screw([0.0; 3], TW, 720.0, 3.0))
}
