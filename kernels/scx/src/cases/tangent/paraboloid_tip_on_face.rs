use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    union(&boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?, &paraboloid(8.0, 12.5)?)
}
