use crate::kit::*;
use crate::kit_chamfer::*;

/// Every edge chamfered √6, the four chamfers at each corner cut flat (scx's facet corner).
pub fn build() -> R<Brep> {
    let body = octahedron(10.0)?;
    let all = all_edges(&body);
    blend_corner(&body, &[ask(all, Chamfer::Equal(mm(6.0_f64.sqrt())))], true)
}
