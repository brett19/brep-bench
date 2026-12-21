use crate::kit::*;
use crate::kit_fillet::*;

/// The box from the origin to (40, 30, 20) with the square hole from (16, 2) to (24, 10) right
/// through it; then the edge where its front meets its top rounded to 6, across the hole's mouth.
pub fn build() -> R<Brep> {
    let b = cut(&boxed([0.0; 3], [40.0, 30.0, 20.0])?, &boxed([16.0, 2.0, -1.0], [24.0, 10.0, 21.0])?)?;
    fillet(&b, edges_at(&b, &[[5.0, 0.0, 20.0]])?, 6.0)
}
