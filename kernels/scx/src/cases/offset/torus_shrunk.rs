use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&torus([0.0; 3], [0.0, 0.0, 1.0], 10.0, 3.0)?, -1.5)
}
