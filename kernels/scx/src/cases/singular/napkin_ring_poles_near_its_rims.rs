use crate::kit::*;
use crate::kit_misc::*;

/// The ball with its poles on the line along (3.1, 0, 4), bored by a cylinder past both ends.
pub fn build() -> R<Brep> {
    let b = ball_on([0.0; 3], [3.1, 0.0, 4.0], [0.0, 1.0, 0.0], 5.0)?;
    cut(&b, &zcyl(0.0, 0.0, 3.0, -6.0, 6.0)?)
}
