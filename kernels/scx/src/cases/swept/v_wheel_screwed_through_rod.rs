use crate::kit::*;
use crate::kit_swept::*;

/// The V-wheel (bore 7.5, a 60 degree rim at 10) about the line through (14, 0, 0) along
/// (0, cos h, -sin h), screwed about z at 30 a turn from -144 to 384 degrees.
pub fn build() -> R<Brep> {
    let h = (TAU * 4.5 / 30.0).atan();
    let t = 2.5 * 30f64.to_radians().tan();
    let wheel = turned_profile(polygon(&[[7.5, -t], [10.0, 0.0], [7.5, t]]))?;
    let wheel = place(&wheel, [14.0, 0.0, 0.0], [0.0, h.cos(), -h.sin()], EX)?;
    cut_big(&rod()?, &screw_swept(&wheel, [0.0; 3], UP, -144.0, 384.0, 30.0)?)
}
