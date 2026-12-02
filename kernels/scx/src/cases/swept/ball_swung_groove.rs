use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    let groove = swept(&ball([12.0, 0.0, 0.0], 3.0)?, turn([0.0; 3], UP, 90.0))?;
    cut_big(&boxed([-6.0, -6.0, -8.0], [18.0, 18.0, 0.0])?, &groove)
}
