use crate::kit::*;
use crate::kit_swept::*;

/// As seen from the wheel, the plus turns 540 degrees about z while the wheel's own turn is
/// undone (360 degrees about its axis); that sweep is cut from the wheel.
pub fn build() -> R<Brep> {
    let plus = region(
        polygon(&[
            [4.0, -4.0], [30.0, -4.0], [30.0, 4.0], [4.0, 4.0], [4.0, 30.0], [-4.0, 30.0],
            [-4.0, 4.0], [-30.0, 4.0], [-30.0, -4.0], [-4.0, -4.0], [-4.0, -30.0], [4.0, -30.0],
        ]),
        vec![],
    )?;
    let tool = extrude(&plus, &at([0.0; 3]), -10.0, 0.0)?;
    let cutter = swept(&tool, composed(s_turn([0.0; 3], UP, 540.0), s_turn([-50.0, 0.0, 0.0], UP, 360.0)))?;
    cut_big(&zcyl(-50.0, 0.0, 40.0, -8.0, -2.0)?, &cutter)
}
