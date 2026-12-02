use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&ball([0.0; 3], 5.0)?, &ball([9.999999, 0.0, 0.0], 5.0)?)
}
