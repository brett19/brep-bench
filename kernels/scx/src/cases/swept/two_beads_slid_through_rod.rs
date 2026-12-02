use crate::kit::*;
use crate::kit_swept::*;

/// Two tori on one axis along y (6, 2 and 6, 1.5) joined, slid up 40 past the rod.
pub fn build() -> R<Brep> {
    let beads = union(&torus([11.5, 0.0, -9.0], EY, 6.0, 2.0)?, &torus([11.5, 1.5, -9.0], EY, 6.0, 1.5)?)?;
    let cutter = swept(&beads, slide([0.0, 0.0, 40.0]))?;
    cut_big(&rod()?, &cutter)
}
