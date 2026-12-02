use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0; 3])?;
    let e = edges_at(&b, &[[10.0, 10.0, 5.0]])?;
    blend(&b, &[law_round(&b, e, [10.0, 10.0, 0.0], 2.0, 0.0)?])
}
