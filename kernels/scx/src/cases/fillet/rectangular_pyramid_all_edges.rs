use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let (a, b, h) = (10.0, 6.0, 12.0);
    let corners = [[a, b, 0.0], [-a, b, 0.0], [-a, -b, 0.0], [a, -b, 0.0], [0.0, 0.0, h]];
    let rings = vec![vec![3, 2, 1, 0], vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4]];
    let p = polyhedron(&corners, &rings)?;
    fillet(&p, all_edges(&p), 1.5)
}
