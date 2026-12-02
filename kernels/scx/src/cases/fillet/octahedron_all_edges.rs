use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let a = 10.0;
    let corners = [[a, 0.0, 0.0], [-a, 0.0, 0.0], [0.0, a, 0.0], [0.0, -a, 0.0], [0.0, 0.0, a], [0.0, 0.0, -a]];
    let rings = [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];
    let b = polyhedron(&corners, &rings.map(|r| r.to_vec()))?;
    fillet(&b, all_edges(&b), 2.0)
}
