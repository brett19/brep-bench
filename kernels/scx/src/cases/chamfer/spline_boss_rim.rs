use crate::kit::*;

/// The prism on the periodic uniform cubic B-spline, given as its eight spans, each the cubic
/// Bézier the span is (scx's profile takes a spline as Bézier spans); its top rim chamfered 1.
pub fn build() -> R<Brep> {
    let c = [[-10.0, -5.0], [0.0, -7.0], [10.0, -5.0], [12.0, 4.0], [4.0, 7.0], [0.0, 3.0], [-4.0, 7.0], [-12.0, 4.0]];
    let n = c.len();
    let mix = |w: [f64; 3], i: usize| {
        let (a, b, d) = (c[i % n], c[(i + 1) % n], c[(i + 2) % n]);
        let s = w[0] + w[1] + w[2];
        p2((w[0] * a[0] + w[1] * b[0] + w[2] * d[0]) / s, (w[0] * a[1] + w[1] * b[1] + w[2] * d[1]) / s)
    };
    let spans: Vec<Segment> = (0..n)
        .map(|i| {
            Segment::cubic(
                mix([1.0, 4.0, 1.0], i),
                mix([0.0, 2.0, 1.0], i),
                mix([0.0, 1.0, 2.0], i),
                mix([1.0, 4.0, 1.0], i + 1),
            )
        })
        .collect();
    let body = extrude(&region(spans, vec![])?, &at([0.0; 3]), 0.0, 6.0)?;
    let rim = edges_mid(&body, |m| near(m[2], 6.0));
    chamfer(&body, rim, 1.0)
}
