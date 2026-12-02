use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&torus([8.0, 0.0, 0.0], UP, 3.0, 1.0)?, turn([0.0; 3], UP, 360.0))
}
