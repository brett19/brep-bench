use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, &zcyl(0.0, 0.0, 4.9999, 0.0, 10.0)?)
}
