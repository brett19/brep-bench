use crate::kit::*;

pub fn build() -> R<Brep> {
    let k = cone([0.0; 3], [0.0, 0.0, 1.0], 5.0, 0.0, 10.0)?;
    cut(&k, &boxed([-6.0, -6.0, -1.0], [0.0, 6.0, 11.0])?)
}
