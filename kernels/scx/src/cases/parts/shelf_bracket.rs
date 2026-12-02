use crate::kit::*;
use crate::kit_misc::*;

pub fn build() -> R<Brep> {
    let outline = solid_region(vec![
        ln([0.0, 0.0], [20.0, 0.0]),
        ln([20.0, 0.0], [20.0, 92.0]),
        arc([28.0, 92.0], [20.0, 92.0], [28.0, 100.0], false),
        ln([28.0, 100.0], [100.0, 100.0]),
        ln([100.0, 100.0], [100.0, 120.0]),
        ln([100.0, 120.0], [0.0, 120.0]),
        ln([0.0, 120.0], [0.0, 0.0]),
    ])?;
    // (x, z) in the plane square to y: the frame's y is the world's z, its z the world's -y
    extrude(&outline, &frame([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])?, -5.0, 5.0)
}
