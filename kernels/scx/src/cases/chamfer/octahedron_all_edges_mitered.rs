use crate::kit::*;
use crate::kit_chamfer::*;

/// Every edge chamfered √6 in one call, the four at each corner run on to a point (the mitre).
pub fn build() -> R<Brep> {
    let body = octahedron(10.0)?;
    let all = all_edges(&body);
    blend_corner(&body, &[ask(all, Chamfer::Equal(mm(6.0_f64.sqrt())))], false)
}
