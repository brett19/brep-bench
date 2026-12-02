use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let drum = zcyl(10.0, 0.0, 1.0, -0.5, 0.5)?;
    cut_big(&ring_sector(1.0, 60.0)?, &screw_swept(&drum, [0.0; 3], UP, -140.0, 140.0, 0.5)?)
}
