use crate::kit::*;

pub fn build() -> R<Brep> {
    let z = [0.0, 0.0, 1.0];
    cut(&cone([0.0; 3], z, 5.0, 0.0, 10.0)?, &cone([0.0; 3], z, 4.999, 0.0, 10.0)?)
}
