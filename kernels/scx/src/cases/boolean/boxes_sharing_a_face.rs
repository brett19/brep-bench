use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&boxed([0.0; 3], [10.0; 3])?, &boxed([10.0, 0.0, 0.0], [20.0, 10.0, 10.0])?)
}
