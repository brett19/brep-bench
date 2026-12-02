use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = xz_prism(&[[0.0, 0.0], [10.0, 0.0], [10.0, 3.0], [3.0, 3.0], [3.0, 10.0], [0.0, 10.0]], 0.0, 10.0)?;
    fillet(&b, edges_at(&b, &[[3.0, 5.0, 3.0]])?, 7.0)
}
