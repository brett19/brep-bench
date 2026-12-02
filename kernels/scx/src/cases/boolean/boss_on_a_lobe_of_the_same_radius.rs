//! The dog-bone outline (lobes, waist, concave blends of radius 6) extruded to z = 10, united with
//! the boss of the lobe's radius on the lobe's axis.
use crate::kit::*;
use scx_planar::Sense::{Forward, Reversed};

pub fn build() -> R<Brep> {
    // A blend's centre is 6 off its side, at y = ±10, and 16 from its lobe's centre, at x = ±bx;
    // it meets the lobe 10 along the line between the centres.
    let bx = 30.0 - 156f64.sqrt();
    let (lx, ly) = (30.0 - 10.0 * 156f64.sqrt() / 16.0, 10.0 * 10.0 / 16.0);
    let arc = |c: [f64; 2], a: [f64; 2], b: [f64; 2], s| Segment::arc(p2(c[0], c[1]), p2(a[0], a[1]), p2(b[0], b[1]), s);
    let line = |a: [f64; 2], b: [f64; 2]| Segment::line(p2(a[0], a[1]), p2(b[0], b[1]));
    let outline = vec![
        line([-bx, -4.0], [bx, -4.0]),
        arc([bx, -10.0], [bx, -4.0], [lx, -ly], Reversed),
        arc([30.0, 0.0], [lx, -ly], [lx, ly], Forward),
        arc([bx, 10.0], [lx, ly], [bx, 4.0], Reversed),
        line([bx, 4.0], [-bx, 4.0]),
        arc([-bx, 10.0], [-bx, 4.0], [-lx, ly], Reversed),
        arc([-30.0, 0.0], [-lx, ly], [-lx, -ly], Forward),
        arc([-bx, -10.0], [-lx, -ly], [-bx, -4.0], Reversed),
    ];
    let plate = extrude(&region(outline, vec![])?, &at([0.0; 3]), 0.0, 10.0)?;
    union(&plate, &zcyl(30.0, 0.0, 10.0, 0.0, 30.0)?)
}
