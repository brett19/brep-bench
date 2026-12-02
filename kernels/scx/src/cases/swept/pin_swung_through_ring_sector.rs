use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let pin = cyl([6.0, 0.0, 0.0], EX, 0.5, 5.0)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&pin, -140.0, 140.0)?)
}
