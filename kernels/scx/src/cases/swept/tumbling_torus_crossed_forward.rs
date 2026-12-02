use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    tumbling_torus([3.0, 0.0, 2.0], 0.22, 0.7, 45.0, 20.0, 0.7071, -1.0, -100.0, 100.0)
}
