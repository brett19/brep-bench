use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&nurbs_ball(5.0)?, 2.0)
}
