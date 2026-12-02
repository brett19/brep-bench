use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // turned 45° about z, its seam clear of the points of contact
    let t = torus_in(&frame([0.0; 3], [0.0, 0.0, 1.0], unit([1.0, 1.0, 0.0]))?, 10.0, 3.0)?;
    union(&t, &boxed([-13.0, -13.0, -1.0], [13.0, 13.0, 1.0])?)
}
