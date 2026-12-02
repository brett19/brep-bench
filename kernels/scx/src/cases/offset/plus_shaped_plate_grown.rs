use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&prism(plus_outline(), 2.0)?, 1.0)
}
