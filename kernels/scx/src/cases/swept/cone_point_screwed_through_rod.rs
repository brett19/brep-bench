use crate::kit::*;
use crate::kit_swept::*;

/// The cone along x, point at (4, 0, 0), half-angle 30 degrees, base at x = 12, screwed about z
/// at 6 a turn from -90 to 1350 degrees.
pub fn build() -> R<Brep> {
    let c = cone([4.0, 0.0, 0.0], EX, 0.0, 8.0 * 30f64.to_radians().tan(), 8.0)?;
    cut_big(&rod()?, &screw_swept(&c, [0.0; 3], UP, -90.0, 1350.0, 6.0)?)
}
