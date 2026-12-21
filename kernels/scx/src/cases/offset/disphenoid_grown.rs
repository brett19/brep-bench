use crate::kit::*;
use crate::kit_offset::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (a, b, c) = (param("half_length", 3.0), param("half_width", 3.0), param("half_height", 3.0));
    let corners = [[a, b, c], [a, -b, -c], [-a, b, -c], [-a, -b, c]].map(p3);
    let rings = [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let tet = with_cx(|cx| scx_make::polyhedron(&corners, &rings, cx))?.body;
    grow_round(&tet, param("growth", 1.0))
}
