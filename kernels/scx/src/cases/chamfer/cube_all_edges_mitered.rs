use crate::kit::*;
use crate::kit_chamfer::*;

/// Every edge chamfered 2 in one call, the chamfers at each corner run on to a point (scx's
/// mitre corner).
pub fn build() -> R<Brep> {
    let body = boxed([0.0; 3], [10.0; 3])?;
    let all = all_edges(&body);
    blend_corner(&body, &[ask(all, Chamfer::Equal(mm(2.0)))], false)
}
