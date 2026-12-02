use crate::kit::*;
use crate::kit_swept::*;

/// The box 4 x 3 x 2 on the axes e1, e2, e3 about (-2, -1, -8), pushed by (4, 2, 18).
pub fn build() -> R<Brep> {
    let e1 = [2.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0];
    let e2 = [-2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0];
    let e3 = [1.0 / 3.0, 2.0 / 3.0, -2.0 / 3.0];
    // the frame (e1, e2, -e3) is right-handed; the box's third side runs from +1 to -1 along e3
    let o = along(along(along([-2.0, -1.0, -8.0], -2.0, e1), -1.5, e2), 1.0, e3);
    let b = block_in(&frame(o, [-e3[0], -e3[1], -e3[2]], e1)?, [4.0, 3.0, 2.0])?;
    let hole = swept(&b, slide([4.0, 2.0, 18.0]))?;
    cut_big(&boxed([-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?, &hole)
}
