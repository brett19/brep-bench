use crate::kit::*;
use crate::kit_swept::*;

/// The torus (6, 2) about (11.5, 0, -9), its axis along y, slid up 38 past the rod.
pub fn build() -> R<Brep> {
    let ring = torus([11.5, 0.0, -9.0], EY, 6.0, 2.0)?;
    let cutter = swept(&ring, slide([0.0, 0.0, 38.0]))?;
    cut_big(&rod()?, &cutter)
}
