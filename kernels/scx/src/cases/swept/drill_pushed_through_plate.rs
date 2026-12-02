use crate::kit::*;
use crate::kit_swept::*;

/// The drill (radius 2, a 118 degree point, 8 long) pushed down 20 through the plate.
pub fn build() -> R<Brep> {
    let h1 = 2.0 / 59f64.to_radians().tan();
    let drill = turned_profile(polygon(&[[0.0, 0.0], [2.0, h1], [2.0, 8.0], [0.0, 8.0]]))?;
    let drill = place(&drill, [10.0, 0.0, 6.0], UP, EX)?;
    let hole = swept(&drill, slide([0.0, 0.0, -20.0]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?, &hole)
}
