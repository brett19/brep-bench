use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse(
        "a chamfer whose distance varies along the edge: scx_blend's EdgeLaw varies a round's radius or a chord's width, and its chamfer sizes (Chamfer::Equal, Distances, DistanceAngle) are constant; scx has no variable-distance chamfer",
    )
}
