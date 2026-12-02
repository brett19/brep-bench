use crate::kit::*;
use crate::kit_chamfer::*;

/// The ball above z = 0; its rim chamfered 2.0 in on the flat at 45 degrees to it.
pub fn build() -> R<Brep> {
    let body = common(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, 0.0], [6.0, 6.0, 6.0])?)?;
    let rim = on_zcircle(&body, 0.0, 5.0);
    chamfer_angle(&body, rim, 2.0, 45.0, rz(2.0, 0.0))
}
