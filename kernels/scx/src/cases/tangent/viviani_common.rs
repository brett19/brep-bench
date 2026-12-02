use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the ball's poles on the y axis and its seam through (-10, 0, 0); the cylinder's seam on
    // the line x = 0, y = 0
    let b = ball_in(&frame([0.0; 3], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0])?, 10.0)?;
    let c = cyl_in(&frame([5.0, 0.0, -12.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0])?, 5.0, 24.0)?;
    common(&b, &c)
}
