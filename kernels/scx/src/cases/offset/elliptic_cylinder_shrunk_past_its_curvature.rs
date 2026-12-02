use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&prism(ellipse([0.0, 0.0], 5.0, 3.0), 10.0)?, -2.5)
}
