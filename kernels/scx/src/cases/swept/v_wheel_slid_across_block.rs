use crate::kit::*;
use crate::kit_swept::*;

/// The V-wheel (a triangle section, radius 3 to its 60 degree edge at 6) about the line along
/// y through (-8, 0, 14), slid 36 along x.
pub fn build() -> R<Brep> {
    let t = 3.0 * 30f64.to_radians().tan();
    let wheel = turned_profile(polygon(&[[3.0, -t], [6.0, 0.0], [3.0, t]]))?;
    let wheel = place(&wheel, [-8.0, 0.0, 14.0], EY, EX)?;
    let slot = swept(&wheel, slide([36.0, 0.0, 0.0]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 10.0])?, &slot)
}
