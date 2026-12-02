use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&cyl([-3.0, 0.0, 0.0], EX, 0.5, 8.0)?, turn([0.0; 3], UP, 120.0))
}
