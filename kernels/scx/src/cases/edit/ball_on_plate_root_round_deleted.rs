use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let body = union(&zcyl(0.0, 0.0, 8.0, -2.0, 0.0)?, &ball([0.0, 0.0, 1.0], 3.0)?)?;
    let body = fillet(&body, rim(&body, 0.0, 8.0f64.sqrt()), 1.0)?;
    delete_at(&body, &[rz(4.0 - r2, 1.0 - r2)])
}
