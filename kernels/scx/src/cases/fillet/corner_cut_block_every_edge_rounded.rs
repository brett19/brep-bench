use crate::kit::*;
use crate::kit_fillet::*;

/// The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane
/// x/6 + y/4 + z/2 = 1, every edge rounded to `r`.
pub fn corner_cut_rounded(r: f64) -> R<Brep> {
    let corners = [
        [6.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 14.0, 0.0], [0.0, 14.0, 0.0], [0.0, 4.0, 0.0],
        [0.0, 0.0, 2.0], [20.0, 0.0, 10.0], [20.0, 14.0, 10.0], [0.0, 14.0, 10.0], [0.0, 0.0, 10.0],
    ];
    let rings = vec![
        vec![4, 3, 2, 1, 0],
        vec![6, 7, 8, 9],
        vec![0, 1, 6, 9, 5],
        vec![1, 2, 7, 6],
        vec![2, 3, 8, 7],
        vec![3, 4, 5, 9, 8],
        vec![0, 5, 4],
    ];
    let b = polyhedron(&corners, &rings)?;
    fillet(&b, all_edges(&b), r)
}

pub fn build() -> R<Brep> {
    corner_cut_rounded(1.5)
}
