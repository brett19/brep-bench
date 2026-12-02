use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let l = prism(l_outline(), 8.0)?;
    let inside = edges_mid(&l, |p| near(p[0], 5.0) && near(p[1], 5.0));
    grow_round(&fillet(&l, inside, 4.0)?, 5.0)
}
