use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&half_pipe_sheet()?, toward([0.0, 4.0, 5.0], 2.0), Join::Extend)
}
