use crate::kit::*;
use crate::kit_edit::*;

/// The bore with its beveled floor edge is cut as one turned tool.
pub fn build() -> R<Brep> {
    let block = boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let bore = turned_poly(&[[0.0, 4.0], [3.0, 4.0], [4.0, 5.0], [4.0, 11.0], [0.0, 11.0]])?;
    delete_at(&cut(&block, &bore)?, &[rz(3.5, 4.5)])
}
