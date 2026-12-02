use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0; 3])?;
    fillet(&b, edges_at(&b, &[[10.0, 10.0, 5.0]])?, 2.0)
}
