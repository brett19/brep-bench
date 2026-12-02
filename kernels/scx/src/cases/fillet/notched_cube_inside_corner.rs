use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = cut(&boxed([0.0; 3], [20.0; 3])?, &boxed([10.0; 3], [20.0; 3])?)?;
    fillet(&b, edges_at(&b, &[[15.0, 10.0, 10.0], [10.0, 15.0, 10.0], [10.0, 10.0, 15.0]])?, 3.0)
}
