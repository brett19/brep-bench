use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    tumbling_torus([2.02, 0.0, 1.0], 0.16, 1.01, 1.0, 89.0, 0.0, -1.0, -180.0, 180.0)
}
