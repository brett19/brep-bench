use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = prism(polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0 * 5.0_f64.to_radians().tan()]]), 0.0, 6.0)?;
    fillet(&b, edges_at(&b, &[[0.0, 0.0, 3.0]])?, 0.1)
}
