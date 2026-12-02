use crate::kit::*;
use crate::kit_fillet::*;

/// The bilinear Coons patch of the four quadratic Bézier arcs (scx_make's Coons patch), the four
/// upright sides (each bounded above by its arc, drawn as the same parabola written as a cubic
/// Bézier, the planar profile's curved segment) and the floor, all stitched into one solid.
pub fn build() -> R<Brep> {
    let (a, b, c, d) = ([0.0, 0.0, 10.0], [10.0, 0.0, 10.0], [10.0, 10.0, 10.0], [0.0, 10.0, 10.0]);
    let top = coons([
        side(&[a, [5.0, 0.0, 14.0], b])?,
        side(&[b, [10.0, 5.0, 6.0], c])?,
        side(&[c, [5.0, 10.0, 6.0], d])?,
        side(&[d, [0.0, 5.0, 14.0], a])?,
    ])?;
    // a wall from s = 0 to 10 along its base, its top the parabola through heights 10, `mid`, 10
    let wall = |mid: f64| -> Vec<Segment> {
        let k = 10.0 + 2.0 * (mid - 10.0) / 3.0;
        vec![
            Segment::line(p2(0.0, 0.0), p2(10.0, 0.0)),
            Segment::line(p2(10.0, 0.0), p2(10.0, 10.0)),
            Segment::cubic(p2(10.0, 10.0), p2(10.0 - 10.0 / 3.0, k), p2(10.0 / 3.0, k), p2(0.0, 10.0)),
            Segment::line(p2(0.0, 10.0), p2(0.0, 0.0)),
        ]
    };
    let south = flat(wall(14.0), &upright([0.0; 3], [1.0, 0.0, 0.0])?)?;
    let west = flat(wall(14.0), &upright([0.0; 3], [0.0, 1.0, 0.0])?)?;
    let north = flat(wall(6.0), &upright([0.0, 10.0, 0.0], [1.0, 0.0, 0.0])?)?;
    let east = flat(wall(6.0), &upright([10.0, 0.0, 0.0], [0.0, 1.0, 0.0])?)?;
    let floor = flat(polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]), &at([0.0; 3]))?;
    stitch(&[&top, &south, &west, &north, &east, &floor])
}
