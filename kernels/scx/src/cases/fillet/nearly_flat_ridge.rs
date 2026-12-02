use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let ridge = 5.0 + 4.0 * 0.5_f64.to_radians().tan();
    let b = prism(polygon(&[[0.0, 0.0], [8.0, 0.0], [8.0, 5.0], [4.0, ridge], [0.0, 5.0]]), 0.0, 6.0)?;
    fillet(&b, edges_at(&b, &[[4.0, ridge, 3.0]])?, 180.0)
}
