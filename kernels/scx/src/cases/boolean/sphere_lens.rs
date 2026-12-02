use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&ball([0.0; 3], 5.0)?, &ball([6.0, 0.0, 0.0], 5.0)?)
}
