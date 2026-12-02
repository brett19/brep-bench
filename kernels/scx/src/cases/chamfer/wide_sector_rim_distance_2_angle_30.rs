use crate::kit::*;
use crate::kit_chamfer::*;

/// The ball of radius 5 inside the cone from the origin of half angle cos⁻¹(5.0/13.0); its rim
/// chamfered 2.0 down the cone at 30.0 degrees to it.
pub fn build() -> R<Brep> {
    let cos: f64 = 5.0 / 13.0;
    let (rho, z) = (5.0 * (1.0 - cos * cos).sqrt(), 5.0 * cos);
    let sector = cone([0.0; 3], [0.0, 0.0, 1.0], 0.0, 5.0 * rho / z, 5.0)?;
    let body = common(&ball([0.0; 3], 5.0)?, &sector)?;
    let rim = on_zcircle(&body, z, rho);
    chamfer_angle(&body, rim, 2.0, 30.0, rz(rho / 2.0, z / 2.0))
}
