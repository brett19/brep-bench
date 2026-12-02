use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&ball([1.0, 0.0, 0.0], 2.0)?, turn([0.0; 3], UP, 120.0))
}
