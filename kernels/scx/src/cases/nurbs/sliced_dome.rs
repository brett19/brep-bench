use crate::kit::*;

/// The block under the Bézier dome less everything above the plane z = 4 + x/2: a block whose
/// floor lies in that plane, reaching past the dome on every other side.
pub fn build() -> R<Brep> {
    let rise = [1.0, 0.0, 0.5];
    let above = block_in(&frame([-10.0, -10.0, -1.0], [-0.5, 0.0, 1.0], rise)?, [60.0, 40.0, 40.0])?;
    cut(&super::bezier_dome::block()?, &above)
}
