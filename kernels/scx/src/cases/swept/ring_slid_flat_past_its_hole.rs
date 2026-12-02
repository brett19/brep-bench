use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&torus([0.0; 3], UP, 6.0, 2.0)?, slide([15.0, 0.0, 0.0]))
}
