use crate::kit::*;

pub fn build() -> R<Brep> {
    let (s, d) = (0.0015, 0.000015);
    common(&boxed([0.0; 3], [s; 3])?, &boxed([0.0, 0.0, d], [s, s, s + d])?)
}
