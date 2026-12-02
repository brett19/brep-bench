use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the second turned a quarter turn about z, its seam on +y
    let second = cyl_in(&frame([0.0, 0.0, 6.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])?, 5.0, 10.0)?;
    union(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, &second)
}
