use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = prism(polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 9.9999], [9.9999, 10.0], [0.0, 10.0]]), 0.0, 5.0)?;
    fillet(&b, edges_at(&b, &[[10.0, 9.9999, 2.5], [9.9999, 10.0, 2.5]])?, 1.0)
}
