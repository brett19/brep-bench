use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&boxed([0.0; 3], [10.0; 3])?, &zcyl(5.0, 5.0, 3.0, -1.0, 11.0)?)
}
