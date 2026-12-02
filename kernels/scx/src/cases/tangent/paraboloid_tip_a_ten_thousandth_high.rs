use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    common(&paraboloid(8.0, 8.0)?, &boxed([-9.0, -9.0, -1.0], [9.0, 9.0, 1e-4])?)
}
