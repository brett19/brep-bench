use crate::kit::*;

pub fn build() -> R<Brep> {
    union(&ball([600000.0, -800000.0, 0.0], 5.0)?, &ball([600002.0, -799997.0, 6.0], 4.0)?)
}
