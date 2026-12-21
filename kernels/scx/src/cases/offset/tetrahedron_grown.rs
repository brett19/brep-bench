use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let corners = [[3.0, 3.0, 3.0], [3.0, -3.0, -3.0], [-3.0, 3.0, -3.0], [-3.0, -3.0, 3.0]].map(p3);
    let rings = [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let tet = with_cx(|cx| scx_make::polyhedron(&corners, &rings, cx))?.body;
    grow_round(&tet, 1.0)
}
