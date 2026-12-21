use crate::kit::*;
use crate::kit_fillet::*;

/// The frustum on the rectangle from (-12, -8) to (12, 8), 20 tall, its sides leaning in 15
/// degrees, every edge rounded to 4.
pub fn build() -> R<Brep> {
    let d = 20.0 * 15f64.to_radians().tan();
    let (a, b) = (12.0 - d, 8.0 - d);
    let corners = [
        [-12.0, -8.0, 0.0], [12.0, -8.0, 0.0], [12.0, 8.0, 0.0], [-12.0, 8.0, 0.0],
        [-a, -b, 20.0], [a, -b, 20.0], [a, b, 20.0], [-a, b, 20.0],
    ];
    let rings = vec![vec![3, 2, 1, 0], vec![4, 5, 6, 7], vec![0, 1, 5, 4], vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7]];
    let p = polyhedron(&corners, &rings)?;
    fillet(&p, all_edges(&p), 4.0)
}
