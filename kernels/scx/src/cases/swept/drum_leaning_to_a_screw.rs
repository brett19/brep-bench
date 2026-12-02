use crate::kit::*;
use crate::kit_swept::*;

/// The drum (radius 0.8, 3 long, its middle at (10, 0, 0), leaned 25 degrees toward y) screwed
/// about z at 1 a turn from -140 to 140 degrees through the ring sector.
pub fn build() -> R<Brep> {
    let d = [0.0, sind(25.0), cosd(25.0)];
    let drum = cyl(along([10.0, 0.0, 0.0], -1.5, d), d, 0.8, 3.0)?;
    cut_big(&ring_sector(1.0, 60.0)?, &screw_swept(&drum, [0.0; 3], UP, -140.0, 140.0, 1.0)?)
}
