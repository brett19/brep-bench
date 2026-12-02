use crate::kit::*;
use crate::kit_fillet::*;

/// The post's foot on the ball, the circle of radius 4 at height sqrt(84), rounded 2.
pub fn build() -> R<Brep> {
    let b = union(&ball([0.0; 3], 10.0)?, &zcyl(0.0, 0.0, 4.0, 0.0, 15.0)?)?;
    let rim = on_circle(&b, [0.0, 0.0, 84.0_f64.sqrt()], 4.0);
    fillet(&b, rim, 2.0)
}
