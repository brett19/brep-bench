use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    union(&paraboloid(10.0, 5.0)?, &ball([0.0, 0.0, 5.0], 5.0)?)
}
