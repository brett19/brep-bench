use crate::kit::*;

pub fn build() -> R<Brep> {
    torus([0.0; 3], [0.0, 0.0, 1.0], 10.0, 2.0)
}
