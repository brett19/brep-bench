use crate::kit::*;

pub fn build() -> R<Brep> {
    let (w, big, h) = (0.00075, 0.0007575, 0.0015);
    cut(&boxed([-big, -big, 0.0], [big, big, h])?, &boxed([-w, -w, 0.0], [w, w, h])?)
}
