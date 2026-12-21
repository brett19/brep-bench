use crate::kit::*;
use crate::kit_fillet::*;

/// The block from the origin to (10, 10, 30) less the cylinder of radius 5 about the line
/// x = 5, z = 30 along y: a half-round groove whose rims are two knife edges.
pub fn grooved() -> R<Brep> {
    cut(&boxed([0.0; 3], [10.0, 10.0, 30.0])?, &cyl([5.0, -1.0, 30.0], [0.0, 1.0, 0.0], 5.0, 12.0)?)
}

pub fn build() -> R<Brep> {
    let b = grooved()?;
    fillet(&b, edges_at(&b, &[[0.0, 5.0, 30.0], [10.0, 5.0, 30.0]])?, 3.0)
}
