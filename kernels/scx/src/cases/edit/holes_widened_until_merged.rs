use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let plate = boxed([0.0; 3], [40.0, 30.0, 8.0])?;
    let holes = [zcyl(15.0, 15.0, 3.0, -1.0, 9.0)?, zcyl(25.0, 15.0, 3.0, -1.0, 9.0)?];
    let plate = boolean_all(&plate, &holes, BooleanOp::Subtract)?;
    move_at(&plate, &[[18.0, 15.0, 4.0], [22.0, 15.0, 4.0]], offset(-3.0))
}
