use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = super::drafted_boss_root_rounded::drafted_boss()?;
    fillet(&b, at_height(&b, 17.0), 1.5)
}
