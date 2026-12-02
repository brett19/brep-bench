use crate::kit::*;
use crate::kit_chamfer::*;

/// The plate less the cone z = 1 + r/2 above it, the ball joined; the rim where the seat's cone
/// meets the ball chamfered 2.0 up the cone at 30.0 degrees to it.
pub fn build() -> R<Brep> {
    let plate = zcyl(0.0, 0.0, 8.0, -6.0, 5.0)?;
    let seat = cut(&plate, &cone([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 0.0, 10.0, 5.0)?)?;
    let body = union(&seat, &ball([0.0; 3], 5.0)?)?;
    let rim = on_zcircle(&body, 3.0, 4.0);
    chamfer_angle(&body, rim, 2.0, 30.0, rz(6.0, 4.0))
}
