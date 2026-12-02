use crate::kit::*;
use crate::kit_swept::*;

/// The V-bit (a cone, point at (5, 0, -2), radius 5 at height 5) slid 15 along x.
pub fn build() -> R<Brep> {
    let bit = cone([5.0, 0.0, -2.0], UP, 0.0, 5.0, 5.0)?;
    let groove = swept(&bit, slide([15.0, 0.0, 0.0]))?;
    cut_big(&boxed([0.0, -10.0, -10.0], [30.0, 10.0, 0.0])?, &groove)
}
