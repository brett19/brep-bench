use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&prism(l_outline(), 8.0)?, -1.0)
}
