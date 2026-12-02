use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&prism(ellipse([0.0, 0.0], 10.0, 2.0), 10.0)?, 1.0)
}
