use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = crate::cases::fillet::half_round_groove_knife_edges::grooved()?;
    chamfer(&b, edges_at(&b, &[[0.0, 5.0, 30.0], [10.0, 5.0, 30.0]])?, 3.0)
}
