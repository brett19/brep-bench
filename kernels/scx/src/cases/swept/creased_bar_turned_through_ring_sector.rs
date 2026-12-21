use crate::kit::*;
use crate::kit_swept::*;

/// The drafted bar as a polyhedron: its sections at h = -4, 0 and 4 are rectangles in the
/// (a, b) plane, joined by two caps and eight trapezoids; turned about z from -140 to 140
/// degrees through the ring sector.
pub fn build() -> R<Brep> {
    let t = 2f64.to_radians().tan();
    let v = [0.0, cosd(20.0), -sind(20.0)];
    let n = [0.0, sind(20.0), cosd(20.0)];
    let mut corners = Vec::new();
    for h in [-4.0_f64, 0.0, 4.0] {
        let d = h.abs() * t;
        let (a0, a1, b) = (10.0 + d, 13.0 - d, 2.0 - d);
        for (a, bb) in [(a0, -b), (a1, -b), (a1, b), (a0, b)] {
            corners.push(p3(along(along([a, 0.0, 0.0], bb, v), h, n)));
        }
    }
    // counter-clockwise seen from outside: the top as drawn, the bottom reversed
    let mut rings = vec![vec![8, 9, 10, 11], vec![0, 3, 2, 1]];
    for k in 0..2 {
        for j in 0..4 {
            let j1 = (j + 1) % 4;
            rings.push(vec![4 * k + j, 4 * k + j1, 4 * (k + 1) + j1, 4 * (k + 1) + j]);
        }
    }
    let bar = with_cx(|cx| scx_make::polyhedron(&corners, &rings, cx))?.body;
    cut_big(&ring_sector(1.0, 60.0)?, &z_turn_swept(&bar, -140.0, 140.0)?)
}
