use crate::kit::*;
use crate::kit_chamfer::*;

/// Every edge chamfered 2, the three chamfers at each corner cut flat (scx's facet corner).
pub fn build() -> R<Brep> {
    let body = boxed([0.0; 3], [10.0; 3])?;
    let all = all_edges(&body);
    blend_corner(&body, &[ask(all, Chamfer::Equal(mm(2.0)))], true)
}
