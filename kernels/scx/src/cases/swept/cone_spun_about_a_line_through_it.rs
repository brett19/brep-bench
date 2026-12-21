use crate::kit::*;
use crate::kit_swept::*;

/// The cone (point 2 behind the origin along w, 30 degrees up from x; half-angle 25, 7 long)
/// turned 150 degrees about z.
pub fn build() -> R<Brep> {
    let w = [cosd(30.0), 0.0, sind(30.0)];
    let f = frame(along([0.0; 3], -2.0, w), w, [-sind(30.0), 0.0, cosd(30.0)])?;
    let c = with_cx(|cx| scx_make::cone(&f, [mm(0.0), mm(7.0 * 25f64.to_radians().tan())], mm(7.0), cx))?.body;
    swept(&c, turn([0.0; 3], UP, 150.0))
}
