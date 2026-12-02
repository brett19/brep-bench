use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&boxed([-5.0; 3], [5.0; 3])?, &ball([0.0; 3], 50f64.sqrt())?)
}
