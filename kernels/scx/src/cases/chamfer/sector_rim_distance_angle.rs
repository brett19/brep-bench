use crate::kit::*;
use crate::kit_chamfer::*;
use crate::params::param;

/// The ball of radius `radius` inside the cone from the origin of half angle `half_angle`; its
/// rim chamfered `distance` down the cone at `angle` degrees to it.
pub fn build() -> R<Brep> {
    let r = param("radius", 5.0);
    let alpha = param("half_angle", (4.0_f64 / 5.0).acos().to_degrees()).to_radians();
    let (d, angle) = (param("distance", 2.0), param("angle", 45.0));
    let (rho, z) = (r * alpha.sin(), r * alpha.cos());
    let sector = cone([0.0; 3], [0.0, 0.0, 1.0], 0.0, r * alpha.tan(), r)?;
    let body = common(&ball([0.0; 3], r)?, &sector)?;
    let rim = on_zcircle(&body, z, rho);
    chamfer_angle(&body, rim, d, angle, rz(rho / 2.0, z / 2.0))
}
