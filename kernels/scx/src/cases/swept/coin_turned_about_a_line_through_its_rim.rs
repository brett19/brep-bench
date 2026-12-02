use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&cyl([2.0, 0.0, 0.0], EY, 2.0, 0.5)?, turn([0.0; 3], UP, 90.0))
}
