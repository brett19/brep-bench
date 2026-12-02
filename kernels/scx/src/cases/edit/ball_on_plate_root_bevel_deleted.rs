use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let plate = zcyl(0.0, 0.0, 8.0, -2.0, 0.0)?;
    let ball = ball([0.0, 0.0, 1.0], 3.0)?;
    let bevel = cone([0.0; 3], [0.0, 0.0, 1.0], 4.0, 3.0, 1.0)?;
    let body = boolean_all(&plate, &[ball, bevel], BooleanOp::Union)?;
    delete_at(&body, &[rz(3.5, 0.5)])
}
