use crate::kit::*;
use crate::kit_swept::*;

/// The half of the drum (radius 1 about (10, 0), |z| <= 0.5) with y <= 0, turned about z from
/// -140 to 30 degrees.
pub fn build() -> R<Brep> {
    let half = common(&zcyl(10.0, 0.0, 1.0, -0.5, 0.5)?, &boxed([9.0, -1.0, -0.5], [11.0, 0.0, 0.5])?)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&half, -140.0, 30.0)?)
}
