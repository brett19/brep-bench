use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let ring = torus([10.0, 0.0, 0.0], UP, 1.0, 0.4)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&ring, -140.0, 30.0)?)
}
