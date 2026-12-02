use crate::kit::*;
use crate::kit_boolean::*;

pub fn build() -> R<Brep> {
    // the seam in the plane x = 0 on the side y > 0
    let t = torus_in(&frame([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])?, 5.0, 3.0)?;
    // a block on the side z > 3x/4 of the plane 3x − 4z = 0, reaching past the torus
    let (n, u) = ([-0.6, 0.0, 0.8], [0.8, 0.0, 0.6]);
    let l = 20.0;
    let o = [-l * u[0], -l, -l * u[2]];
    cut(&t, &block_in(&frame(o, n, u)?, [2.0 * l, 2.0 * l, l])?)
}
