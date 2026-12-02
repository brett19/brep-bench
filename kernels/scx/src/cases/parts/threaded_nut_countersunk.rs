use crate::kit::*;
use crate::kit_misc::*;

/// The hexagonal prism bored at radius 3; the thread's trapezoid (run on into the wall to
/// radius 3.1) screwed past both faces, cut to the nut's height and joined; then both
/// countersink cones cut.
pub fn build() -> R<Brep> {
    let c = 10.0 / 3f64.sqrt();
    let hex: Vec<[f64; 2]> = (0..6).map(|k| { let a = (60.0 * k as f64).to_radians(); [c * a.cos(), c * a.sin()] }).collect();
    let nut = cut(&extrude(&region(polygon(&hex), vec![])?, &at([0.0; 3]), 0.0, 5.2)?, &zcyl(0.0, 0.0, 3.0, -1.0, 6.2)?)?;
    let r1 = 3.0 - 5.0 * 3f64.sqrt() / 16.0;
    let w = |r: f64| 0.25 + (r - r1) * 2.0 / 3f64.sqrt();
    let thread = common(&ridge(r1, w(r1), 3.1, w(3.1), -1.0, 1.0, 8.0)?, &zcyl(0.0, 0.0, 3.5, 0.0, 5.2)?)?;
    let nut = union(&nut, &thread)?;
    let h = 3.24 / 3f64.sqrt();
    let top = cone([0.0, 0.0, 5.2 - h], [0.0, 0.0, 1.0], 0.0, (h + 1.0) * 3f64.sqrt(), h + 1.0)?;
    let bottom = cone([0.0, 0.0, h], [0.0, 0.0, -1.0], 0.0, (h + 1.0) * 3f64.sqrt(), h + 1.0)?;
    boolean_all(&nut, &[top, bottom], BooleanOp::Subtract)
}
