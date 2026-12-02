use crate::kit::*;
use crate::kit_chamfer::*;

/// The four top edges chamfered 1 across the top face and 2 down the sides.
pub fn build() -> R<Brep> {
    let body = boxed([0.0; 3], [20.0, 10.0, 6.0])?;
    let top = edges_mid(&body, |m| near(m[2], 6.0));
    chamfer_two(&body, top, 1.0, 2.0, [10.0, 5.0, 6.0])
}
