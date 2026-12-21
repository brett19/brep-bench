use crate::kit::*;
use crate::kit_swept::*;

/// The regular tetrahedron in the cube (3, -1, -1) to (5, 1, 1), screwed about z at 5 a turn
/// through 540 degrees.
pub fn build() -> R<Brep> {
    let corners = [[5.0, 1.0, 1.0], [5.0, -1.0, -1.0], [3.0, 1.0, -1.0], [3.0, -1.0, 1.0]].map(p3);
    let rings = [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let t = with_cx(|cx| scx_make::polyhedron(&corners, &rings, cx))?.body;
    swept(&t, screw([0.0; 3], UP, 540.0, 5.0))
}
