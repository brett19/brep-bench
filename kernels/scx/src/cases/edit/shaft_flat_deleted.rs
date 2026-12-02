use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let shaft = cut(&zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?, &boxed([-6.0, -6.0, -1.0], [6.0, -4.0, 21.0])?)?;
    delete_at(&shaft, &[[0.0, -4.0, 10.0]])
}
