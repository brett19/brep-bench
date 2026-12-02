use crate::kit::*;
use crate::kit_swept::*;

/// The bar 3 x 4 x 3 on the axes ep, eq, n (n leaned 20 degrees from z, ep turned 5 degrees
/// about it) with a corner at (10, 0, 0) - 2 eq, turned about z from -140 to 140 degrees
/// through the ring sector.
pub fn build() -> R<Brep> {
    let u = [cosd(20.0), 0.0, -sind(20.0)];
    let n = [sind(20.0), 0.0, cosd(20.0)];
    let ep = [cosd(5.0) * u[0], sind(5.0), cosd(5.0) * u[2]];
    let eq = [-sind(5.0) * u[0], cosd(5.0), -sind(5.0) * u[2]];
    let bar = block_in(&frame(along([10.0, 0.0, 0.0], -2.0, eq), n, ep)?, [3.0, 4.0, 3.0])?;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&bar, -140.0, 140.0)?)
}
