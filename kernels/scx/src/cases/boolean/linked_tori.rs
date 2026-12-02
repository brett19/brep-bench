use crate::kit::*;

pub fn build() -> R<Brep> {
    let a = torus([0.0; 3], [0.0, 0.0, 1.0], 3.0, 0.5)?;
    union(&a, &torus([3.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 0.5)?)
}
