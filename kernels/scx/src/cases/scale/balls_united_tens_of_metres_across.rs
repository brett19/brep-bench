use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([0.0; 3], 50000.0)?, &ball([20000.0, 30000.0, 60000.0], 40000.0)?)
}
