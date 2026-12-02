use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&boxed([0.0; 3], [10.0; 3])?, &zcyl(10.0, 5.0, 5.0, 0.0, 10.0)?)
}
