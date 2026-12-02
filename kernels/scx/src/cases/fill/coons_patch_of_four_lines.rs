use crate::kit::*;
use crate::kit_fillet::*;

/// The bilinear Coons patch of the four straight edges (scx_make's Coons patch), the four
/// upright sides and the floor as flat sheets, all stitched into one solid.
pub fn build() -> R<Brep> {
    let (a, b, c, d) = ([0.0, 0.0, 5.0], [10.0, 0.0, 5.0], [10.0, 10.0, 15.0], [0.0, 10.0, 5.0]);
    let top = coons([side(&[a, b])?, side(&[b, c])?, side(&[c, d])?, side(&[d, a])?])?;
    let low = polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [0.0, 5.0]]);
    let rising = polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 15.0], [0.0, 5.0]]);
    let south = flat(low.clone(), &upright([0.0; 3], [1.0, 0.0, 0.0])?)?;
    let west = flat(low, &upright([0.0; 3], [0.0, 1.0, 0.0])?)?;
    let north = flat(rising.clone(), &upright([0.0, 10.0, 0.0], [1.0, 0.0, 0.0])?)?;
    let east = flat(rising, &upright([10.0, 0.0, 0.0], [0.0, 1.0, 0.0])?)?;
    let floor = flat(polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]), &at([0.0; 3]))?;
    stitch(&[&top, &south, &west, &north, &east, &floor])
}
