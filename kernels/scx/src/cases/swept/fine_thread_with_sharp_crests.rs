use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let bar = boxed([4.5, -8.0, -0.45], [12.0, 8.0, 0.45])?;
    cut_big(&rod()?, &screw_swept(&bar, [0.0; 3], UP, -180.0, 7380.0, 1.0)?)
}
