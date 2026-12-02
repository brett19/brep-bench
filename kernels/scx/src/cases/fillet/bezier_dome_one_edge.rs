use crate::kit::*;
use crate::kit_fillet::*;

/// The bicubic Bézier patch as a NURBS face; the four upright sides as flat sheets, each bounded
/// above by the patch's edge there (the cubic of that row or column of control points); the
/// floor; all stitched into one solid. Then the edge in the side y = 0 rounded 1.
pub fn build() -> R<Brep> {
    let z = [[4.0, 6.0, 7.0, 5.0], [6.0, 14.0, 12.0, 7.0], [5.0, 13.0, 16.0, 8.0], [3.0, 6.0, 8.0, 6.0]];
    let mut net = Vec::new();
    for (i, row) in z.iter().enumerate() {
        for (j, h) in row.iter().enumerate() {
            net.push([20.0 * i as f64 / 3.0, 20.0 * j as f64 / 3.0, *h]);
        }
    }
    let cubic = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let dome = nurbs_surface((3, cubic.clone()), (3, cubic), 4, net, None)?;
    let top = nurbs_face(&dome, [0.0, 1.0], [0.0, 1.0])?;
    // a side from s = 0 to 20 along its base, its top the cubic of heights `h`
    let wall = |h: [f64; 4]| -> Vec<Segment> {
        let t = |k: usize| p2(20.0 * k as f64 / 3.0, h[k]);
        vec![
            Segment::line(p2(0.0, 0.0), p2(20.0, 0.0)),
            Segment::line(p2(20.0, 0.0), t(3)),
            Segment::cubic(t(3), t(2), t(1), t(0)),
            Segment::line(t(0), p2(0.0, 0.0)),
        ]
    };
    let col = |j: usize| [z[0][j], z[1][j], z[2][j], z[3][j]];
    let south = flat(wall(col(0)), &upright([0.0; 3], [1.0, 0.0, 0.0])?)?;
    let north = flat(wall(col(3)), &upright([0.0, 20.0, 0.0], [1.0, 0.0, 0.0])?)?;
    let west = flat(wall(z[0]), &upright([0.0; 3], [0.0, 1.0, 0.0])?)?;
    let east = flat(wall(z[3]), &upright([20.0, 0.0, 0.0], [0.0, 1.0, 0.0])?)?;
    let floor = flat(polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]]), &at([0.0; 3]))?;
    let block = stitch(&[&top, &south, &north, &west, &east, &floor])?;
    let rim = edges_all(&block, |p| near(p[1], 0.0) && p[2] > 2.5 && p[0] > -1e-9 && p[0] < 20.0 + 1e-9);
    fillet(&block, rim, 1.0)
}
