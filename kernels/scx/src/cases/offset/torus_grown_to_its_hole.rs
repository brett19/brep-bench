use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&torus([0.0; 3], [0.0, 0.0, 1.0], 4.0, 2.0)?, 2.0)
}
