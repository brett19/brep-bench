use crate::kit::*;
use crate::kit_swept::*;

/// The bull-nose cutter (drawn about z, tip at the origin), leaned 30 degrees and pushed
/// straight down 8 into the block.
pub fn build() -> R<Brep> {
    let mill = turned_profile(vec![
        ln([0.0, 0.0], [1.5, 0.0]),
        arc([1.5, 0.5], [1.5, 0.0], [2.0, 0.5], true),
        ln([2.0, 0.5], [2.0, 3.0]),
        ln([2.0, 3.0], [0.0, 3.0]),
        ln([0.0, 3.0], [0.0, 0.0]),
    ])?;
    let mill = place(&mill, [0.0, 0.0, 4.0], [sind(30.0), 0.0, cosd(30.0)], [cosd(30.0), 0.0, -sind(30.0)])?;
    let pocket = swept(&mill, slide([0.0, 0.0, -8.0]))?;
    cut_big(&boxed([-8.0, -8.0, -8.0], [8.0, 8.0, 0.0])?, &pocket)
}
