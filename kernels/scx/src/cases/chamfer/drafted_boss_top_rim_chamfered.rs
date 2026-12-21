use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = crate::cases::fillet::drafted_boss_root_rounded::drafted_boss()?;
    chamfer(&b, at_height(&b, 17.0), 1.5)
}
