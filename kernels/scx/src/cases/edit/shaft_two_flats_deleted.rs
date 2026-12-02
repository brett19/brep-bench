use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let shaft = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let flats = [boxed([4.0, -6.0, -1.0], [6.0, 6.0, 21.0])?, boxed([-6.0, -6.0, -1.0], [-4.0, 6.0, 21.0])?];
    let shaft = boolean_all(&shaft, &flats, BooleanOp::Subtract)?;
    delete_at(&shaft, &[[4.0, 0.0, 10.0], [-4.0, 0.0, 10.0]])
}
