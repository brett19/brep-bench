use crate::kit::*;
use crate::kit_offset::*;
use crate::params::param;

/// The cap of the sphere of radius `radius` within `half_angle` of +z (above latitude
/// 90° − `half_angle`), thickened away from the centre.
pub fn build() -> R<Brep> {
    let r = param("radius", 10.0);
    let alpha = param("half_angle", 0.6_f64.acos().to_degrees());
    let t = param("thickness", 2.0);
    let s = scx_surface::Sphere::new(at([0.0; 3]), mm(r), scx_num::frame::Sense::Forward)?;
    let v0 = s.from_step(p2(0.0, (90.0 - alpha).to_radians())).y;
    let sheet = face_sheet(scx_surface::Surface::Sphere(s), 0.0, v0, 1.0, 1.0)?;
    thick(&sheet, toward([0.0, 0.0, r + 1.0], t), Join::Extend)
}
