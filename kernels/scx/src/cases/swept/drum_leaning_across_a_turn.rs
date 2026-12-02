use crate::kit::*;
use crate::kit_swept::*;

/// The drum (radius 1, 3 long, centred on (5, 1.2, 0), leaned 25 degrees toward x) turned 100
/// degrees about z through the ring (radius 3 to 8, |z| <= 2.5).
pub fn build() -> R<Brep> {
    let d = [sind(25.0), 0.0, cosd(25.0)];
    let drum = cyl(along([5.0, 1.2, 0.0], -1.5, d), d, 1.0, 3.0)?;
    let ring = revolve_z(&rect(3.0, -2.5, 8.0, 2.5)?, 360.0)?;
    cut_big(&ring, &swept(&drum, turn([0.0; 3], UP, 100.0))?)
}
