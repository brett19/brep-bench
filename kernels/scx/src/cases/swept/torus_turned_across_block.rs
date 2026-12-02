use crate::kit::*;
use crate::kit_swept::*;

/// The torus (2.5, 2) about (5, 0, 0), its axis leaned 25 degrees toward y, turned about z
/// from -140 to 140 degrees through the ring sector.
pub fn build() -> R<Brep> {
    let ring = torus([5.0, 0.0, 0.0], [0.0, sind(25.0), cosd(25.0)], 2.5, 2.0)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&ring, -140.0, 140.0)?)
}
