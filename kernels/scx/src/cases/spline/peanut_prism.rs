use crate::kit::*;
use crate::kit_sweep::*;

/// The periodic cubic B-spline as its twelve spans, each the uniform cubic of four consecutive
/// control points converted to its Bézier form by scx-nurbs (clamping its knots), extruded 10.
pub fn build() -> R<Brep> {
    let p: [[f64; 2]; 12] = [
        [14.0, 0.0], [12.0, 8.0], [4.0, 6.0], [0.0, -21.0 / 8.0], [-4.0, 6.0], [-12.0, 8.0],
        [-14.0, 0.0], [-12.0, -8.0], [-4.0, -6.0], [0.0, 21.0 / 8.0], [4.0, -6.0], [12.0, -8.0],
    ];
    let uniform = knots(3, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])?;
    let mut segs = Vec::new();
    for k in 0..12 {
        let pts: Vec<[f64; 3]> = (0..4).map(|i| { let q = p[(k + i) % 12]; [q[0], q[1], 0.0] }).collect();
        let span = curve(uniform.clone(), pts, None)?.clamped()?;
        let b = cubics(&span)?;
        let q = b[0];
        segs.push(Segment::cubic(p2(q[0][0], q[0][1]), p2(q[1][0], q[1][1]), p2(q[2][0], q[2][1]), p2(q[3][0], q[3][1])));
    }
    // the spans' ends are computed by each one separately: join them exactly
    for k in 0..12 {
        let next = segs[(k + 1) % 12].start();
        if let Segment::Cubic { end, .. } = &mut segs[k] {
            *end = next;
        }
    }
    extrude(&region(segs, vec![])?, &at([0.0; 3]), 0.0, 10.0)
}
