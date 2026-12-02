use crate::kit::*;

pub fn build() -> R<Brep> {
    let t = torus([0.0; 3], [0.0, 0.0, 1.0], 10.0, 3.0)?;
    union(&t, &zcyl(0.0, 0.0, 13.0, -1.0, 1.0)?)
}
