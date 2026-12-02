use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let post = union(&zcyl(0.0, 0.0, 8.0, -4.0, 0.0)?, &zcyl(0.0, 0.0, 3.0, 0.0, 8.0)?)?;
    let foot = edges_mid(&post, |p| near(p[2], 0.0) && near(p[0].hypot(p[1]), 3.0));
    grow_round(&fillet(&post, foot, 2.0)?, 3.0)
}
