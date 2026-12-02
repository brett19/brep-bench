use crate::kit::*;
use crate::kit_edit::*;

/// The bore with its rounded floor edge is cut as one turned tool.
pub fn build() -> R<Brep> {
    let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let block = boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let bore = turned(vec![
        ln([0.0, 4.0], [3.0, 4.0]),
        arc([3.0, 5.0], [3.0, 4.0], [4.0, 5.0], true),
        ln([4.0, 5.0], [4.0, 11.0]),
        ln([4.0, 11.0], [0.0, 11.0]),
        ln([0.0, 11.0], [0.0, 4.0]),
    ])?;
    delete_at(&cut(&block, &bore)?, &[rz(3.0 + r2, 5.0 - r2)])
}
