use crate::kit::*;

pub fn build() -> R<Brep> {
    let b = common(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, &boxed([-6.0, 0.0, -1.0], [6.0, 6.0, 11.0])?)?;
    fillet(&b, all_edges(&b), 1.0)
}
