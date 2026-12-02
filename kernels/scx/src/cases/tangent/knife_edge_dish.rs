use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, &ball([0.0, 0.0, 10.0], 5.0)?)
}
