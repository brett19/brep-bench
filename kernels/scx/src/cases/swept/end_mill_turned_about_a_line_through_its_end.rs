use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let mill = zcyl(1.5, 0.0, 3.0, -2.0, 4.0)?;
    let cutter = swept(&mill, turn([0.0; 3], UP, 120.0))?;
    cut_big(&boxed([-10.0, -10.0, -5.0], [10.0, 10.0, 0.0])?, &cutter)
}
