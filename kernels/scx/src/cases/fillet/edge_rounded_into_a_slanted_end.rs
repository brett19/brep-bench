use crate::kit::*;
use crate::kit_fillet::*;

/// The box from the origin to (40, 20, 12), its end at x = 40 cut aslant by the plane
/// x = 40 - y tan 20 - z tan 15, as a polyhedron.
pub fn slanted_block() -> R<Brep> {
    let (a, b) = (20f64.to_radians().tan(), 15f64.to_radians().tan());
    let x = |y: f64, z: f64| 40.0 - y * a - z * b;
    let corners = [
        [0.0, 0.0, 0.0], [x(0.0, 0.0), 0.0, 0.0], [x(20.0, 0.0), 20.0, 0.0], [0.0, 20.0, 0.0],
        [0.0, 0.0, 12.0], [x(0.0, 12.0), 0.0, 12.0], [x(20.0, 12.0), 20.0, 12.0], [0.0, 20.0, 12.0],
    ];
    let rings = vec![vec![3, 2, 1, 0], vec![4, 5, 6, 7], vec![0, 1, 5, 4], vec![2, 3, 7, 6], vec![3, 0, 4, 7], vec![1, 2, 6, 5]];
    polyhedron(&corners, &rings)
}

pub fn build() -> R<Brep> {
    let b = slanted_block()?;
    fillet(&b, edges_at(&b, &[[10.0, 0.0, 12.0]])?, 3.0)
}
