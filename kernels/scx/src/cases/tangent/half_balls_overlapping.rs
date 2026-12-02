use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the first's poles on the z axis, the second's on the x axis
    let top = cut(&ball([0.0; 3], 5.0)?, &boxed([-6.0; 3], [6.0, 6.0, 0.0])?)?;
    let side = ball_in(&frame([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?, 5.0)?;
    let side = cut(&side, &boxed([-6.0; 3], [0.0, 6.0, 6.0])?)?;
    union(&top, &side)
}
