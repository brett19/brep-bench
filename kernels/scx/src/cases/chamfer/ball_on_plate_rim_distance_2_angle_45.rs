use crate::kit::*;
use crate::kit_chamfer::*;

/// The plate joined to the ball; the circle where they meet chamfered 2.0 out on the plate's top
/// at 45.0 degrees to it.
pub fn build() -> R<Brep> {
    let body = union(&zcyl(0.0, 0.0, 8.0, -6.0, 0.0)?, &ball([0.0; 3], 5.0)?)?;
    let rim = on_zcircle(&body, 0.0, 5.0);
    chamfer_angle(&body, rim, 2.0, 45.0, rz(7.0, 0.0))
}
