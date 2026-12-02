use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let block = cut(&boxed([0.0; 3], [40.0, 30.0, 10.0])?, &zcyl(20.0, 15.0, 5.0, -1.0, 11.0)?)?;
    move_at(&block, &[[2.0, 2.0, 10.0]], translate([0.0, 0.0, 6.0]))
}
