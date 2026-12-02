use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([0.0; 3], 5.0)?, &ball([4.8, 0.0, 3.6], 5.0)?)
}
