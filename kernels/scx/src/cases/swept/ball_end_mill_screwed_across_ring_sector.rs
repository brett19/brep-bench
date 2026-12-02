use crate::kit::*;
use crate::kit_swept::*;

/// The ball-end mill (a half ball of radius 1 under a cylinder to z 3) about the vertical line
/// through (10, 0), screwed about z at 3 a turn from -60 to 60 degrees across the ring sector
/// (-30 to 30 degrees, |z| <= 2).
pub fn build() -> R<Brep> {
    let mill = turned_profile(vec![
        arc([0.0, 0.0], [0.0, -1.0], [1.0, 0.0], true),
        ln([1.0, 0.0], [1.0, 3.0]),
        ln([1.0, 3.0], [0.0, 3.0]),
        ln([0.0, 3.0], [0.0, -1.0]),
    ])?;
    let mill = place(&mill, [10.0, 0.0, 0.0], UP, EX)?;
    let block = turned(&ring_sector(2.0, 60.0)?, [0.0; 3], UP, -30.0)?;
    cut_big(&block, &screw_swept(&mill, [0.0; 3], UP, -60.0, 60.0, 3.0)?)
}
