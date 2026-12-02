use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let body = union(&zcyl(0.0, 0.0, 8.0, -4.0, 0.0)?, &zcyl(0.0, 0.0, 3.0, 0.0, 8.0)?)?;
    delete_at(&body, &[rz(3.0, 4.0), rz(1.5, 8.0)])
}
