use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // a block above the plane z = 1e-6 y, reaching past the cube
    let n = unit([0.0, -1e-6, 1.0]);
    let y = [0.0, n[2], -n[1]];
    let l = 20.0;
    let o = [-l, -l * y[1], -l * y[2]];
    let above = block_in(&frame(o, n, [1.0, 0.0, 0.0])?, [2.0 * l, 2.0 * l, l])?;
    common(&boxed([-5.0, -5.0, -10.0], [5.0, 5.0, 0.0])?, &above)
}
