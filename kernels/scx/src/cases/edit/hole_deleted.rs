use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let block = cut(&boxed([-10.0, -5.0, 0.0], [10.0, 5.0, 10.0])?, &zcyl(0.0, 0.0, 3.0, -1.0, 11.0)?)?;
    delete_at(&block, &[rz(3.0, 5.0)])
}
