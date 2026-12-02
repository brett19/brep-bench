use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&open_box_sheet()?, toward([-0.5, 5.0, 5.0], 1.0), Join::Extend)
}
