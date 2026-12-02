use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [4.0, 8.0, 5.0])?;
    fillet(&b, edges_at(&b, &[[0.0, 8.0, 2.5], [4.0, 8.0, 2.5]])?, 1.999_999_95)
}
