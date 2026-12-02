use crate::kit::*;
use crate::kit_misc::*;

/// The ball with its poles on the y axis and its seam through (-10000, 0, 0); the cylinder's
/// seam on the z axis, away from the tangent point.
pub fn build() -> R<Brep> {
    let b = ball_on([0.0; 3], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], 10000.0)?;
    let c = cyl_on([5000.0, 0.0, -12000.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], 5000.0, 24000.0)?;
    common(&b, &c)
}
