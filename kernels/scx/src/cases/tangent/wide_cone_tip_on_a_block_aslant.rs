use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    let block = boxed([-10.0, -10.0, -4.0], [10.0, 10.0, 0.0])?;
    union(&block, &cone([0.0; 3], unit([1.0, 0.3, 3.0]), 0.0, 3.0, 3.0)?)
}
