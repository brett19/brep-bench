use crate::kit::*;
use crate::kit_swept::*;

/// The bar whose section (in y = 0) is the closed uniform cubic B-spline of seven control
/// points, each span written as its cubic Bezier segment, carried from y = -8 to 8; screwed
/// about z at 6 a turn from -90 to 1350 degrees.
pub fn build() -> R<Brep> {
    let p = [[3.5, 0.0], [4.5, -1.5], [8.0, -1.5], [12.0, -1.0], [12.0, 1.0], [8.0, 1.5], [4.5, 1.5]];
    let n = p.len();
    let mix = |w: [f64; 3], a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        p2(w[0] * a[0] + w[1] * b[0] + w[2] * c[0], w[0] * a[1] + w[1] * b[1] + w[2] * c[1])
    };
    let spans = (0..n)
        .map(|i| {
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[(i + 2) % n], p[(i + 3) % n]);
            Segment::cubic(
                mix([1.0 / 6.0, 4.0 / 6.0, 1.0 / 6.0], a, b, c),
                mix([0.0, 2.0 / 3.0, 1.0 / 3.0], a, b, c),
                mix([0.0, 1.0 / 3.0, 2.0 / 3.0], a, b, c),
                mix([1.0 / 6.0, 4.0 / 6.0, 1.0 / 6.0], b, c, d),
            )
        })
        .collect();
    // drawn in (x, z): the frame whose z axis is -y
    let bar = extrude(&region(spans, vec![])?, &frame([0.0; 3], [0.0, -1.0, 0.0], EX)?, -8.0, 8.0)?;
    cut_big(&rod()?, &screw_swept(&bar, [0.0; 3], UP, -90.0, 1350.0, 6.0)?)
}
