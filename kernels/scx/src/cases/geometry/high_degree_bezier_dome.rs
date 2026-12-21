use crate::kit::*;
use crate::kit_misc::*;

/// The patch of degree 15 and the five flat faces under it, each a Bezier sheet of degree 15
/// along the patch's edges (so that faces meeting along an edge share its control points): each
/// side the region between the floor and the patch's edge curve in its plane, ruled straight
/// down; the floor the flat square. The six sheets are stitched into a solid.
pub fn build() -> R<Brep> {
    let z = |i: usize, j: usize| 4.0 + ((3 * i + 5 * j) % 7) as f64;
    let g = |k: usize| 20.0 * k as f64 / 15.0;
    let k15: Vec<f64> = [vec![0.0; 16], vec![1.0; 16]].concat();
    let k1 = vec![0.0, 0.0, 1.0, 1.0];
    let sheet = |deg: [usize; 2], kv: Vec<f64>, rows: usize, pts: Vec<[f64; 3]>| -> R<Brep> {
        Ok(made(|cx| Ok(scx_make::nurbs_sheet(nurbs_surface(deg, k15.clone(), kv, rows, pts, None)?, None, cx)?))?.body)
    };
    let grid = |f: &dyn Fn(usize, usize) -> [f64; 3]| (0..16).flat_map(|i| (0..16).map(move |j| (i, j))).map(|(i, j)| f(i, j)).collect::<Vec<_>>();
    let top = sheet([15, 15], k15.clone(), 16, grid(&|i, j| [g(i), g(j), z(i, j)]))?;
    let floor = sheet([15, 15], k15.clone(), 16, grid(&|i, j| [g(i), g(j), 0.0]))?;
    // each side: along its edge (u, degree 15) and down to the floor (v, degree 1)
    let side = |at: &dyn Fn(usize) -> (f64, f64, f64)| -> R<Brep> {
        let pts = (0..16).flat_map(|k| { let (x, y, h) = at(k); [[x, y, 0.0], [x, y, h]] }).collect();
        sheet([15, 1], k1.clone(), 16, pts)
    };
    let s0 = side(&|k| (0.0, g(k), z(0, k)))?;
    let s1 = side(&|k| (20.0, g(k), z(15, k)))?;
    let s2 = side(&|k| (g(k), 0.0, z(k, 0)))?;
    let s3 = side(&|k| (g(k), 20.0, z(k, 15)))?;
    stitched(&[&top, &floor, &s0, &s1, &s2, &s3])
}
