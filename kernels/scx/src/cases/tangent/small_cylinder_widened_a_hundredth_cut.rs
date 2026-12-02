use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&zcyl(0.0, 0.0, 0.0007575, 0.0, 0.0015)?, &zcyl(0.0, 0.0, 0.00075, 0.0, 0.0015)?)
}
