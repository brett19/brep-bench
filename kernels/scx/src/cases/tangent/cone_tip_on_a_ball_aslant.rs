use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    let c = cone([0.0; 3], unit([1.0, -0.3, 6.0]), 0.0, 5.0, 8.0)?;
    union(&c, &ball([0.0, 0.0, -2.0], 2.0)?)
}
