use crate::kit::*;
use crate::kit_swept::*;

/// The torus (3, 1) about (0, 0, 4), its axis leaned 35 degrees, pushed down 8 into the block.
pub fn build() -> R<Brep> {
    let ring = torus([0.0, 0.0, 4.0], [sind(35.0), 0.0, cosd(35.0)], 3.0, 1.0)?;
    let pocket = swept(&ring, slide([0.0, 0.0, -8.0]))?;
    cut_big(&boxed([-8.0, -8.0, -8.0], [8.0, 8.0, 0.0])?, &pocket)
}
