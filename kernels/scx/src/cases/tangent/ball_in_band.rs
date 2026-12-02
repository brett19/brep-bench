use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([0.0; 3], 5.0)?, &zcyl(0.0, 0.0, 5.0, -3.0, 3.0)?)
}
