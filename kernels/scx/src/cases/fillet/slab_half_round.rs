use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0, 4.0, 6.0])?;
    fillet(&b, edges_at(&b, &[[5.0, 0.0, 6.0], [5.0, 4.0, 6.0]])?, 2.0)
}
