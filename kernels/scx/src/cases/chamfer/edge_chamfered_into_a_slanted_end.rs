use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = crate::cases::fillet::edge_rounded_into_a_slanted_end::slanted_block()?;
    chamfer(&b, edges_at(&b, &[[10.0, 0.0, 12.0]])?, 3.0)
}
