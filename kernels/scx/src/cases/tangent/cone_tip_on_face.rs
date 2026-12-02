use crate::kit::*;

pub fn build() -> R<Brep> {
    let block = boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    union(&block, &cone([0.0; 3], [0.0, 0.0, 1.0], 0.0, 5.0, 15.0)?)
}
