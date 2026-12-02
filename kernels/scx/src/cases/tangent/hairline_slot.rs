use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&boxed([0.0; 3], [10.0; 3])?, &boxed([5.0, -1.0, 5.0], [5.000001, 11.0, 11.0])?)
}
