use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&bent_sheet()?, toward([-5.0, 4.0, -0.5], 1.0), Join::Extend)
}
