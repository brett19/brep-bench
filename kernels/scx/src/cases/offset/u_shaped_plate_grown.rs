use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let outline = polygon(&[[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [6.0, 9.0], [6.0, 3.0], [3.0, 3.0], [3.0, 9.0], [0.0, 9.0]]);
    grow_round(&prism(outline, 2.0)?, 1.0)
}
