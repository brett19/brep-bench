use crate::kit::*;
use crate::kit_swept::*;

/// The domed mill (radius 1, its end a cap of the ball of radius 2 about (0, 1.2), up to 3)
/// about the vertical line through (10, 0), turned about z from -140 to 30 degrees.
pub fn build() -> R<Brep> {
    let r3 = 3f64.sqrt();
    let mill = turned_profile(vec![
        arc([0.0, 1.2], [0.0, -0.8], [1.0, 1.2 - r3], true),
        ln([1.0, 1.2 - r3], [1.0, 3.0]),
        ln([1.0, 3.0], [0.0, 3.0]),
        ln([0.0, 3.0], [0.0, -0.8]),
    ])?;
    let mill = place(&mill, [10.0, 0.0, 0.0], UP, EX)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&mill, -140.0, 30.0)?)
}
