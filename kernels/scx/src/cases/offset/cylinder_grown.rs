use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, 1.0)
}
