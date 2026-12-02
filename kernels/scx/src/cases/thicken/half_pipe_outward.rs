use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&half_pipe_sheet()?, toward([0.0, 5.5, 5.0], 1.0), Join::Extend)
}
