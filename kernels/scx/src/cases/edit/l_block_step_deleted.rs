use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let l = prism(polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]]), 0.0, 8.0)?;
    delete_at(&l, &[[5.0, 10.0, 4.0], [12.0, 5.0, 4.0]])
}
