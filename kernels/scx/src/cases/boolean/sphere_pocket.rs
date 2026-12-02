use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&boxed([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0])?, &ball([0.0; 3], 5.0)?)
}
