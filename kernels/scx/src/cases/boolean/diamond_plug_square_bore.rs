use crate::kit::*;

pub fn build() -> R<Brep> {
    let stock = cut(&boxed([-2.0, -2.0, 0.0], [2.0, 2.0, 1.0])?, &boxed([-1.0, -1.0, -1.0], [1.0, 1.0, 2.0])?)?;
    let diamond = region(polygon(&[[1.5, 0.0], [0.0, 1.5], [-1.5, 0.0], [0.0, -1.5]]), vec![])?;
    union(&stock, &extrude(&diamond, &at([0.0; 3]), 0.0, 1.0)?)
}
