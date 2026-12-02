use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the seam on the wall's line y = z, at 45° to the lines of contact
    let f = frame([-10.0, 0.0, 0.0], [1.0, 0.0, 0.0], unit([0.0, 1.0, 1.0]))?;
    union(&boxed([-5.0; 3], [5.0; 3])?, &cyl_in(&f, 5.0, 20.0)?)
}
