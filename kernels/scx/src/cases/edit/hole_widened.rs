use crate::kit::*;
use crate::kit_edit::*;

/// The hole's wall is offset 2 away from the solid's inside (along its outward normal, -2).
pub fn build() -> R<Brep> {
    let block = cut(&boxed([0.0; 3], [40.0, 30.0, 8.0])?, &zcyl(20.0, 15.0, 5.0, -1.0, 9.0)?)?;
    move_at(&block, &[[25.0, 15.0, 4.0]], offset(-2.0))
}
