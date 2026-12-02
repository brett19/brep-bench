use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&hemisphere_sheet()?, Thicken::Both { out: mm(1.0), inside: mm(1.0) }, Join::Extend)
}
