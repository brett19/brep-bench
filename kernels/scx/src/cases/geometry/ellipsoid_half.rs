use crate::kit::*;
use crate::kit_misc::*;

/// The NURBS ellipsoid (the ball stretched by 6, 4 and 3) less a block below z = 0.
pub fn build() -> R<Brep> {
    let e = nurbs_solid(nurbs_ball([6.0, 4.0, 3.0])?)?;
    cut(&e, &boxed([-7.0, -5.0, -4.0], [7.0, 5.0, 0.0])?)
}
