use crate::kit::*;
use crate::kit_swept::*;

/// The V-wheel (radius 7.5 to its 60 degree edge at 10) about the line through (14, 0, 10)
/// leaned 20 degrees toward y, turned a whole turn about z round the rod.
pub fn build() -> R<Brep> {
    let t = 2.5 * 30f64.to_radians().tan();
    let wheel = turned_profile(polygon(&[[7.5, -t], [10.0, 0.0], [7.5, t]]))?;
    let wheel = place(&wheel, [14.0, 0.0, 10.0], [0.0, sind(20.0), cosd(20.0)], [-1.0, 0.0, 0.0])?;
    cut_big(&rod()?, &swept(&wheel, turn([0.0; 3], UP, 360.0))?)
}
