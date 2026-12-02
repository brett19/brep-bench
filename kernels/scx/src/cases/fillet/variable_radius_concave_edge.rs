use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = xz_prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 4.0], [6.0, 4.0], [6.0, 12.0], [0.0, 12.0]], 0.0, 10.0)?;
    let e = edges_at(&b, &[[6.0, 5.0, 4.0]])?;
    blend(&b, &[law_round(&b, e, [6.0, 0.0, 4.0], 1.0, 3.0)?])
}
