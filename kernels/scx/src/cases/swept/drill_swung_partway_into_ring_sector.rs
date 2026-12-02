use crate::kit::*;
use crate::kit_swept::*;

/// The drill (radius 1, a 118 degree point at z -0.8, up to 3) about the vertical line through
/// (10, 0), turned about z from -140 to 30 degrees.
pub fn build() -> R<Brep> {
    let h1 = -0.8 + 1.0 / 59f64.to_radians().tan();
    let drill = turned_profile(polygon(&[[0.0, -0.8], [1.0, h1], [1.0, 3.0], [0.0, 3.0]]))?;
    let drill = place(&drill, [10.0, 0.0, 0.0], UP, EX)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&drill, -140.0, 30.0)?)
}
