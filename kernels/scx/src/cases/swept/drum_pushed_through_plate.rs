use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let drum = cyl([6.0, 0.0, -5.0], EX, 2.0, 8.0)?;
    let slot = swept(&drum, slide([0.0, 0.0, 16.0]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?, &slot)
}
