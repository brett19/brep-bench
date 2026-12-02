use crate::kit::*;
use crate::kit_swept::*;

/// The bar 3 x 4 x 6 on the axes w, y, l (l leaned 20 degrees from z), centred on (10, 0, 0),
/// turned about z from -140 to 140 degrees through the ring sector.
pub fn build() -> R<Brep> {
    let w = [cosd(20.0), 0.0, -sind(20.0)];
    let l = [sind(20.0), 0.0, cosd(20.0)];
    let o = along(along([10.0, 0.0, 0.0], -2.0, EY), -3.0, l);
    let bar = block_in(&frame(o, l, w)?, [3.0, 4.0, 6.0])?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&bar, -140.0, 140.0)?)
}
