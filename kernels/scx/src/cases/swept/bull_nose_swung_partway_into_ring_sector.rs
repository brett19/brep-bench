use crate::kit::*;
use crate::kit_swept::*;

/// The bull-nose mill (radius 1, corner 0.3, from z -0.5 to 0.5) about the vertical line
/// through (10, 0), turned about z from -140 to 30 degrees into the ring sector.
pub fn build() -> R<Brep> {
    let mill = turned_profile(vec![
        ln([0.0, -0.5], [0.7, -0.5]),
        arc([0.7, -0.2], [0.7, -0.5], [1.0, -0.2], true),
        ln([1.0, -0.2], [1.0, 0.5]),
        ln([1.0, 0.5], [0.0, 0.5]),
        ln([0.0, 0.5], [0.0, -0.5]),
    ])?;
    let mill = place(&mill, [10.0, 0.0, 0.0], UP, EX)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&mill, -140.0, 30.0)?)
}
