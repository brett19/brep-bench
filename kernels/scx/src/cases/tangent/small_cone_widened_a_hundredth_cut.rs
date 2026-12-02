use crate::kit::*;

pub fn build() -> R<Brep> {
    let z = [0.0, 0.0, 1.0];
    cut(&cone([0.0; 3], z, 0.0007575, 0.0, 0.0015)?, &cone([0.0; 3], z, 0.00075, 0.0, 0.0015)?)
}
