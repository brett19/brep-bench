use crate::kit::*;
use crate::kit_swept::*;

/// The oblate spheroid (6, 6, 1.5) about (10.5, 0, 0), its short axis (0, cos h, -sin h): the
/// unit ball stretched along those axes; screwed about z at 30 a turn from -90 to 330 degrees.
pub fn build() -> R<Brep> {
    let h = (TAU * 4.75 / 30.0).atan();
    let a = [0.0, h.cos(), -h.sin()];
    let b = cross(a, EX);
    let stretch = Affine::from_axes(v3([6.0, 0.0, 0.0]), v3(b.map(|c| 6.0 * c)), v3(a.map(|c| 1.5 * c)), p3([10.5, 0.0, 0.0]));
    let wheel = moved(&ball([0.0; 3], 1.0)?, &stretch)?;
    cut_big(&rod()?, &screw_swept(&wheel, [0.0; 3], UP, -90.0, 330.0, 30.0)?)
}
