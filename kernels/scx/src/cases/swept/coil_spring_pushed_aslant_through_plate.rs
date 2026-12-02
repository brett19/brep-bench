use crate::kit::*;
use crate::kit_swept::*;

/// The spring is the ball of radius 0.4 about (2, 0, -12) screwed three turns about z at 1.5 a
/// turn; it is slid by (3, 1, 18) and that sweep cut from the plate.
pub fn build() -> R<Brep> {
    let spring = swept(&ball([2.0, 0.0, -12.0], 0.4)?, screw([0.0; 3], UP, 1080.0, 1.5))?;
    let hole = swept(&spring, slide([3.0, 1.0, 18.0]))?;
    cut_big(&boxed([-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?, &hole)
}
