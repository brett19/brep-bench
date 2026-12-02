use crate::kit::*;
use crate::kit_misc::*;

/// The shank turned from its outline; the ridge's trapezoid (run on into the core to radius
/// r1 - 0.2) screwed past both ends and cut by the point's cone (a frustum from z = 0 to 16
/// narrowing at 45 degrees to r1 - 0.2), then joined to the shank.
pub fn build() -> R<Brep> {
    let r1 = 3.0 - 5.0 * 3f64.sqrt() / 16.0;
    let shank = revolve_z(&region(polygon(&[[0.0, 0.0], [3.0, 0.0], [3.0, 0.5], [r1, 3.0], [r1, 15.8], [r1 - 0.2, 16.0], [0.0, 16.0]]), vec![])?, 360.0)?;
    let w = |r: f64| 0.125 + (3.0 - r) * 2.0 / 3f64.sqrt();
    let r0 = r1 - 0.2;
    let thread = ridge(r0, w(r0), 3.0, w(3.0), -0.5, 1.0, 18.0)?;
    let point = cone([0.0; 3], [0.0, 0.0, 1.0], r1 - 0.2 + 16.0, r1 - 0.2, 16.0)?;
    union(&shank, &common(&thread, &point)?)
}
