use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([0.0; 3], 0.005)?, &ball([0.002, 0.003, 0.006], 0.004)?)
}
