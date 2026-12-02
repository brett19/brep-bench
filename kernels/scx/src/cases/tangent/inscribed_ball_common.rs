use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&boxed([0.0; 3], [10.0; 3])?, &ball([5.0; 3], 5.0)?)
}
