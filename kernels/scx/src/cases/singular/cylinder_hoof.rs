use crate::kit::*;
use crate::kit_misc::*;

/// The cylinder less the block below z = 0 and the block above z = x tan 30.
pub fn build() -> R<Brep> {
    let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
    let c0 = zcyl(0.0, 0.0, 5.0, -1.0, 10.0)?;
    let below = boxed([-6.0, -6.0, -2.0], [6.0, 6.0, 0.0])?;
    let above = beyond([0.0; 3], [-s, 0.0, c], [c, 0.0, s], 20.0)?;
    boolean_all(&c0, &[below, above], BooleanOp::Subtract)
}
