use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [20.0, 10.0, 2.0])?;
    fillet(&b, edges_at(&b, &[[10.0, 10.0, 0.0], [10.0, 10.0, 2.0]])?, 0.9999)
}
