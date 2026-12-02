use crate::kit::*;
use crate::kit_misc::*;

/// The ball of radius 20 at (15, 0, 0) screwed about z by two whole turns, rising 30 a turn.
pub fn build() -> R<Brep> {
    let b = ball([15.0, 0.0, 0.0], 20.0)?;
    sweep_body(&b, &screw_motion([0.0; 3], [0.0, 0.0, 1.0], 720.0, 30.0))
}
