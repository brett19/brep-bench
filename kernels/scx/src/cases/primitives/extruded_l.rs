use crate::kit::*;

pub fn build() -> R<Brep> {
    let l = region(polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]]), vec![])?;
    extrude(&l, &at([0.0; 3]), 0.0, 8.0)
}
