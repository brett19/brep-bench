use crate::kit::*;

pub fn build() -> R<Brep> {
    let t = torus([0.0; 3], [0.0, 0.0, 1.0], 10.0, 2.0)?;
    cut(&t, &boxed([-13.0, -13.0, -3.0], [0.0, 13.0, 3.0])?)
}
