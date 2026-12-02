use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&puck()?, -3.0)
}
