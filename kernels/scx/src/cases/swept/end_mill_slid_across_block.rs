use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let mill = zcyl(-5.0, 0.0, 2.0, 7.0, 15.0)?;
    let slot = swept(&mill, slide([30.0, 0.0, 0.0]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 10.0])?, &slot)
}
