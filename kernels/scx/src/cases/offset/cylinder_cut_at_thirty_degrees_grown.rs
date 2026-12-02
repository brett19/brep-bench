use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&slant_cylinder(30.0)?, 1.0)
}
