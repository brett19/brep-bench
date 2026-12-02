use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([0.0; 3], 15.0)?, &cone([0.0, 0.0, -25.0], [0.0, 0.0, 1.0], 0.0, 12.0, 16.0)?)
}
