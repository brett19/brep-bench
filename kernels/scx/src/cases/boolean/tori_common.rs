use crate::kit::*;

pub fn build() -> R<Brep> {
    let a = torus([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 5.0, 2.0)?;
    common(&a, &torus([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 5.0, 2.0)?)
}
