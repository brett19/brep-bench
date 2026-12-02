use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [20.0, 10.0, 10.0])?;
    blend(&b, &[conic(edges_at(&b, &[[20.0, 5.0, 10.0]])?, 0.5, 3.0)?])
}
