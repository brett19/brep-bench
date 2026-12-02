use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&rounded_frustum(false)?, -2.0)
}
