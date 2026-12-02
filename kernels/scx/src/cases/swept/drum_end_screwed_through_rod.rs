use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let mill = cyl([4.0, 0.0, 0.0], EX, 1.2, 8.0)?;
    cut_big(&rod()?, &screw_swept(&mill, [0.0; 3], UP, -90.0, 1350.0, 6.0)?)
}
