use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let frustum = cone([0.0; 3], [0.0, 0.0, 1.0], 6.0, 3.0, 20.0)?;
    let body = cut(&frustum, &boxed([-7.0, -7.0, -1.0], [7.0, -4.0, 21.0])?)?;
    delete_at(&body, &[[0.0, -4.0, 5.0]])
}
