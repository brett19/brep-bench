use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let bar = boxed([10.0, -0.5, -0.6], [11.0, 0.5, 0.6])?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&bar, -140.0, 30.0)?)
}
