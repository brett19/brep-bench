use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let b = boxed([2.5, -0.5, 2.0], [3.5, 0.5, 3.0])?;
    cut_big(&rod()?, &swept(&b, screw([0.0; 3], UP, 720.0, 4.0))?)
}
