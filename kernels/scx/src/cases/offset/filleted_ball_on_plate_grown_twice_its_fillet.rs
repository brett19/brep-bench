use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&ball_on_plate(1.5)?, 3.0)
}
