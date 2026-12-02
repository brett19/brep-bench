use crate::kit::*;
use crate::kit_misc::*;

/// The shell turned from its section; the 90 teeth, each its quadrilateral extruded from z = 1
/// to 10.2; the thread, its trapezoid (run on into the skirt's wall to radius 14) screwed past
/// both ends and cut square at z = 2 and 8.8 by a cylinder: all joined.
pub fn build() -> R<Brep> {
    let shell = revolve_z(&region(polygon(&[[0.0, 10.4], [13.85, 10.4], [13.85, 0.0], [14.75, 0.0], [14.75, 11.6], [0.0, 11.6]]), vec![])?, 360.0)?;
    let th = 4f64.to_radians();
    let p = |r: f64, a: f64| [r * a.cos(), r * a.sin()];
    let mut parts = Vec::new();
    for n in 0..90 {
        let n = n as f64;
        let q = region(polygon(&[p(14.75, (n + 0.5) * th), p(15.05, (n + 0.625) * th), p(15.05, (n + 0.875) * th), p(14.75, (n + 1.0) * th)]), vec![])?;
        parts.push(extrude(&q, &at([0.0; 3]), 1.0, 10.2)?);
    }
    let w = |r: f64| 0.675 + (r - 12.8) * 2.0 / 3f64.sqrt();
    let thread = ridge(12.8, w(12.8), 14.0, w(14.0), 2.0 - 2.7, 2.7, 5.0)?;
    parts.push(common(&thread, &zcyl(0.0, 0.0, 14.5, 2.0, 8.8)?)?);
    boolean_all(&shell, &parts, BooleanOp::Union)
}
