use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse(
        "the case measures the chamfer's distance on a ball as a straight chord from the edge; scx's chamfer (scx_blend Chamfer::Distances) measures each distance in the support's tangent plane at the edge, so on a ball it builds a different cone, and scx has no chord-measured chamfer",
    )
}
