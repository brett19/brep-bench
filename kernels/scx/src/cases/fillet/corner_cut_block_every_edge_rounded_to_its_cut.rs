use crate::kit::*;

pub fn build() -> R<Brep> {
    super::corner_cut_block_every_edge_rounded::corner_cut_rounded(3.0)
}
