use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    tumbling_torus([3.0, 0.0, 2.0], 0.015, 0.25, 45.0, 0.0, 0.5f64.sqrt(), -1.0, -75.0, 75.0)
}
