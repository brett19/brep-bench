use crate::kit::*;
use crate::kit_swept::*;

/// The cube from (-1, -1, -1) to (1, 1, 1) turned a whole turn about its diagonal, cut from the
/// block.
pub fn build() -> R<Brep> {
    let spun = swept(&boxed([-1.0; 3], [1.0; 3])?, turn([-1.0; 3], [1.0; 3], 360.0))?;
    cut_big(&boxed([-3.0; 3], [3.0; 3])?, &spun)
}
