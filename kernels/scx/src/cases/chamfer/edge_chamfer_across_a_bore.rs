use crate::kit::*;
use crate::kit_fillet::*;

/// The box from the origin to (40, 30, 20) bored through along z by radius 4 about (20, 6);
/// then the edge where its front meets its top chamfered 5, across the bore's mouth.
pub fn build() -> R<Brep> {
    let b = cut(&boxed([0.0; 3], [40.0, 30.0, 20.0])?, &zcyl(20.0, 6.0, 4.0, -1.0, 21.0)?)?;
    chamfer(&b, edges_at(&b, &[[5.0, 0.0, 20.0]])?, 5.0)
}
