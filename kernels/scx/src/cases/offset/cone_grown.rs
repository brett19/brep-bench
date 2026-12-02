use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&cone([0.0; 3], [0.0, 0.0, 1.0], 3.0, 0.0, 4.0)?, 1.0)
}
