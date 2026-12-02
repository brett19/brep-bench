use crate::kit::*;
use crate::kit_swept::*;

/// The drafted slot bar: two frusta along x (radius 1 at x = 12 to 1 - 8 tan 3 at x = 4, about
/// y = +-1.5) joined by the trapezoid between them carried across y; screwed about z at 6 a
/// turn from -90 to 1350 degrees.
pub fn build() -> R<Brep> {
    let r4 = 1.0 - 8.0 * 3f64.to_radians().tan();
    let ends = [
        cone([4.0, -1.5, 0.0], EX, r4, 1.0, 8.0)?,
        cone([4.0, 1.5, 0.0], EX, r4, 1.0, 8.0)?,
    ];
    // the trapezoid in (x, z), drawn in the frame whose z axis is -y
    let web = region(polygon(&[[4.0, -r4], [12.0, -1.0], [12.0, 1.0], [4.0, r4]]), vec![])?;
    let web = extrude(&web, &frame([0.0; 3], [0.0, -1.0, 0.0], EX)?, -1.5, 1.5)?;
    let bar = boolean_all(&web, &ends, BooleanOp::Union)?;
    cut_big(&rod()?, &screw_swept(&bar, [0.0; 3], UP, -90.0, 1350.0, 6.0)?)
}
