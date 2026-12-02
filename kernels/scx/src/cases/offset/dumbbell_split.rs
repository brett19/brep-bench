use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let outline = polygon(&[
        [0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [14.0, 4.0], [14.0, 0.0], [24.0, 0.0],
        [24.0, 10.0], [14.0, 10.0], [14.0, 6.0], [10.0, 6.0], [10.0, 10.0], [0.0, 10.0],
    ]);
    grow_round(&prism(outline, 6.0)?, -1.5)
}
