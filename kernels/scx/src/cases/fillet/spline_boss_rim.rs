use crate::kit::*;
use crate::kit_fillet::*;

/// scx's planar profiles take no B-spline segment, so the periodic uniform cubic B-spline is
/// drawn as its eight cubic Bézier spans (the same curve: each span's Bézier points from its
/// four control points by the uniform B-spline's change of basis). The prism's top rim rounded 1.
pub fn build() -> R<Brep> {
    let p = [[-10.0, -5.0], [0.0, -7.0], [10.0, -5.0], [12.0, 4.0], [4.0, 7.0], [0.0, 3.0], [-4.0, 7.0], [-12.0, 4.0]];
    let mix = |w: [f64; 3], a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let s = w[0] + w[1] + w[2];
        p2((w[0] * a[0] + w[1] * b[0] + w[2] * c[0]) / s, (w[0] * a[1] + w[1] * b[1] + w[2] * c[1]) / s)
    };
    let spans = (0..8)
        .map(|i| {
            let [a, b, c, d] = [p[i], p[(i + 1) % 8], p[(i + 2) % 8], p[(i + 3) % 8]];
            Segment::cubic(mix([1.0, 4.0, 1.0], a, b, c), mix([0.0, 2.0, 1.0], a, b, c), mix([0.0, 1.0, 2.0], a, b, c), mix([1.0, 4.0, 1.0], b, c, d))
        })
        .collect();
    let b = prism(spans, 0.0, 6.0)?;
    fillet(&b, at_height(&b, 6.0), 1.0)
}
