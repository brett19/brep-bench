use crate::kit::*;
use crate::kit_misc::*;

/// The star outline (tip arcs, fillet arcs and the straight sides tangent to both, between
/// them), extruded 12 along y with a 2 degree draft inward (scx's tapered extrusion).
pub fn build() -> R<Brep> {
    let t = [33.1, 0.0];
    let d = 15.9 / 2f64.sqrt();
    let f = [d, d];
    // the side's normal n: n.(t - f) = 4 + 3, the tip circle 4 on one side, the fillet 3 on the other
    let (dx, dy) = (t[0] - f[0], t[1] - f[1]);
    let l2 = dx * dx + dy * dy;
    let (a, b) = (7.0 / l2, (1.0 / l2 - 49.0 / (l2 * l2)).sqrt());
    let n = [a * dx + b * dy, a * dy - b * dx];
    let n = if t[1] - 4.0 * n[1] > 0.0 { n } else { [a * dx - b * dy, a * dy + b * dx] };
    let pa = [t[0] - 4.0 * n[0], t[1] - 4.0 * n[1]];
    let pb = [f[0] + 3.0 * n[0], f[1] + 3.0 * n[1]];
    let rot = |p: [f64; 2], k: usize| (0..k).fold(p, |p, _| [-p[1], p[0]]);
    let mut segs = Vec::new();
    for k in 0..4 {
        let (am, a1, b1, b2, a2) = (rot([pa[0], -pa[1]], k), rot(pa, k), rot(pb, k), rot([pb[1], pb[0]], k), rot([pa[1], pa[0]], k));
        segs.push(arc(rot(t, k), am, a1, true));
        segs.push(ln(a1, b1));
        segs.push(arc(rot(f, k), b1, b2, false));
        segs.push(ln(b2, a2));
    }
    let star = solid_region(segs)?;
    // the frame's z along +y, its x the world's x: the outline's second coordinate is -z
    let fr = frame([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let taper = scx_taper::Taper::new(2f64.to_radians(), scx_taper::Corner::Extend);
    Ok(with_cx(|cx| scx_taper::extrude(&star, &fr, scx_make::Span::new(mm(0.0), mm(12.0)), taper, cx))?.body)
}
