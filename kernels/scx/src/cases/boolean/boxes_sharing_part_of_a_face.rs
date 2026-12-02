use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&boxed([0.0; 3], [10.0; 3])?, &boxed([5.0, 0.0, 10.0], [15.0, 10.0, 20.0])?)
}
