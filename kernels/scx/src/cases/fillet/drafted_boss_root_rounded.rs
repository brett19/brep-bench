use crate::kit::*;
use crate::kit_fillet::*;

/// The plate from (-30, -25, 0) to (30, 25, 5), and on it the boss on the rectangle from
/// (-15, -10) to (15, 10), its corners rounded to 5, rising to z = 17 with its sides drafted 5
/// degrees inward (scx's tapered extrusion).
pub fn drafted_boss() -> R<Brep> {
    let plate = boxed([-30.0, -25.0, 0.0], [30.0, 25.0, 5.0])?;
    let foot = region(rounded(&[([-15.0, -10.0], 5.0), ([15.0, -10.0], 5.0), ([15.0, 10.0], 5.0), ([-15.0, 10.0], 5.0)]), vec![])?;
    let taper = scx_taper::Taper::new(5f64.to_radians(), scx_taper::Corner::Extend);
    let span = scx_make::Span::new(mm(5.0), mm(17.0));
    let boss = with_cx(|cx| scx_taper::extrude(&foot, &at([0.0; 3]), span, taper, cx))?.body;
    union(&plate, &boss)
}

pub fn build() -> R<Brep> {
    let b = drafted_boss()?;
    let root = edges_all(&b, |p| near(p[2], 5.0) && p[0].abs() < 15.001 && p[1].abs() < 10.001);
    fillet(&b, root, 2.0)
}
