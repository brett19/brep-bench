use crate::kit::*;
use crate::kit_chamfer::*;

/// The ball above z = 3 joined to the frustum below it; the rim chamfered 1.0 down the cone at
/// 45.0 degrees to it.
pub fn build() -> R<Brep> {
    let cap = common(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, 3.0], [6.0, 6.0, 6.0])?)?;
    let body = union(&cap, &cone([0.0; 3], [0.0, 0.0, 1.0], 2.0, 4.0, 3.0)?)?;
    let rim = on_zcircle(&body, 3.0, 4.0);
    chamfer_angle(&body, rim, 1.0, 45.0, rz(3.0, 1.5))
}
