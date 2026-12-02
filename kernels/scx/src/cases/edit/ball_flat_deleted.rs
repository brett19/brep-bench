use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let flat = cut(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, 3.0], [6.0, 6.0, 9.0])?)?;
    delete_at(&flat, &[[0.0, 0.0, 3.0]])
}
