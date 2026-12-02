use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the second turned a quarter turn about z from the first
    let t = torus([0.0; 3], [0.0, 0.0, 1.0], 10.0, 3.0)?;
    let top = cut(&t, &boxed([-14.0, -14.0, -4.0], [14.0, 14.0, 0.0])?)?;
    let t2 = torus_in(&frame([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])?, 10.0, 3.0)?;
    let side = cut(&t2, &boxed([-14.0, -14.0, -4.0], [0.0, 14.0, 4.0])?)?;
    union(&top, &side)
}
