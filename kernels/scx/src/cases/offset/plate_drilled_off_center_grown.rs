use crate::kit::*;
use crate::kit_offset::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (l, w, t) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let (r, x, y) = (param("radius", 3.0), param("x", 0.0), param("y", 0.0));
    let plate = cut(&boxed([-l / 2.0, -w / 2.0, 0.0], [l / 2.0, w / 2.0, t])?, &zcyl(x, y, r, -1.0, t + 1.0)?)?;
    grow_round(&plate, param("growth", 1.0))
}
