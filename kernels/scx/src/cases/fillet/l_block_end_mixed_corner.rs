use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = union(&boxed([0.0; 3], [20.0, 10.0, 6.0])?, &boxed([0.0; 3], [6.0, 10.0, 20.0])?)?;
    fillet(&b, edges_at(&b, &[[6.0, 5.0, 6.0], [6.0, 0.0, 13.0], [13.0, 0.0, 6.0]])?, 2.0)
}
