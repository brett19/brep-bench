use crate::kit::*;
use crate::kit_edit::*;

/// The hole and its countersink are cut as one turned tool.
pub fn build() -> R<Brep> {
    let block = boxed([-10.0, -5.0, 0.0], [10.0, 5.0, 10.0])?;
    let tool = turned_poly(&[[0.0, -1.0], [2.0, -1.0], [2.0, 8.0], [5.0, 11.0], [0.0, 11.0]])?;
    delete_at(&cut(&block, &tool)?, &[rz(3.0, 9.0)])
}
