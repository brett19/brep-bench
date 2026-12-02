use crate::kit::*;
use crate::kit_offset::*;

/// The cap of the sphere of radius 10 above z = 6 (latitude asin 0.6), thickened outward.
pub fn build() -> R<Brep> {
    let s = scx_surface::Sphere::new(at([0.0; 3]), mm(10.0), scx_num::frame::Sense::Forward)?;
    let v0 = s.from_step(p2(0.0, 0.6_f64.asin())).y;
    let sheet = face_sheet(scx_surface::Surface::Sphere(s), 0.0, v0, 1.0, 1.0)?;
    thick(&sheet, toward([0.0, 0.0, 11.0], 2.0), Join::Extend)
}
