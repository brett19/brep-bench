use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let cutter = cone([10.0, 0.0, -0.6], UP, 0.4, 1.0, 2.0)?;
    cut_big(&ring_sector(1.0, 60.0)?, &screw_swept(&cutter, [0.0; 3], UP, -140.0, 140.0, 2.0)?)
}
