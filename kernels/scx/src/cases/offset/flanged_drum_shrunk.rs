use crate::kit::*;
use crate::kit_offset::*;

/// The drum and its flange as one section turned about z, shrunk by 1.
pub fn build() -> R<Brep> {
    let drum = rev(polygon(&[
        [0.0, 0.0], [8.0, 0.0], [8.0, 2.2], [11.0, 2.2], [11.0, 3.8], [8.0, 3.8], [8.0, 6.0], [0.0, 6.0],
    ]))?;
    grow_round(&drum, -1.0)
}
