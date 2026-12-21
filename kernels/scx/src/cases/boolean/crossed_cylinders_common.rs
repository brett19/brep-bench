use crate::kit::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (r, angle, len) = (param("radius", 5.0), param("angle", 90.0).to_radians(), param("length", 30.0));
    let d = [angle.cos(), angle.sin(), 0.0];
    let x = cyl([-len / 2.0, 0.0, 0.0], [1.0, 0.0, 0.0], r, len)?;
    common(&x, &cyl([-len / 2.0 * d[0], -len / 2.0 * d[1], 0.0], d, r, len)?)
}
