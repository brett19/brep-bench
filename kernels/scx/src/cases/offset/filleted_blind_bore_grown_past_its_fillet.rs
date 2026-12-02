use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let bored = cut(&zcyl(0.0, 0.0, 10.0, 0.0, 8.0)?, &zcyl(0.0, 0.0, 5.0, 2.0, 9.0)?)?;
    let floor_rim = edges_mid(&bored, |p| near(p[2], 2.0) && near(p[0].hypot(p[1]), 5.0));
    grow_round(&fillet(&bored, floor_rim, 2.0)?, 3.0)
}
