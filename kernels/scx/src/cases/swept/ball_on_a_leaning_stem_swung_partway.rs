use crate::kit::*;
use crate::kit_swept::*;

/// The ball (0.8 about (10, 0, 0)) on a stem (radius 0.4, 3 long, leaned 20 degrees toward y),
/// turned about z from -140 to 30 degrees into the ring sector.
pub fn build() -> R<Brep> {
    let tool = union(&ball([10.0, 0.0, 0.0], 0.8)?, &cyl([10.0, 0.0, 0.0], [0.0, sind(20.0), cosd(20.0)], 0.4, 3.0)?)?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&tool, -140.0, 30.0)?)
}
