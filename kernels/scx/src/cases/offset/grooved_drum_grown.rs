use crate::kit::*;
use crate::kit_offset::*;

/// The drum and its groove as one section turned about z, grown by 1.
pub fn build() -> R<Brep> {
    let drum = rev(polygon(&[
        [0.0, 0.0], [10.0, 0.0], [10.0, 4.2], [7.0, 4.2], [7.0, 5.8], [10.0, 5.8], [10.0, 10.0], [0.0, 10.0],
    ]))?;
    grow_round(&drum, 1.0)
}
