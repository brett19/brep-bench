use crate::kit::*;

pub fn build() -> R<Brep> {
    let (r, h, d) = (0.00075, 0.0015, 0.000015);
    common(&zcyl(0.0, 0.0, r, 0.0, h)?, &zcyl(0.0, 0.0, r, d, h + d)?)
}
