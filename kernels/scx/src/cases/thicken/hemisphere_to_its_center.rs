use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&hemisphere_sheet()?, toward([0.0, 0.0, 2.5], 5.0), Join::Extend)
}
