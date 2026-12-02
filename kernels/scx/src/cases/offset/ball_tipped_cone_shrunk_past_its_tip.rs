use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&ball_tipped_cone()?, -1.5)
}
