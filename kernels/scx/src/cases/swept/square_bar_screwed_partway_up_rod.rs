use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let bar = boxed([4.0, -8.0, -1.0], [12.0, 8.0, 1.0])?;
    cut_big(&rod()?, &screw_swept(&bar, [0.0; 3], UP, -120.0, 600.0, 6.0)?)
}
