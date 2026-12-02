use crate::kit::*;

/// scx's holes go to a depth or through the whole body, so the hole through the upper arm alone
/// is cut by a cylinder from inside the gap to above the arm.
pub fn build() -> R<Brep> {
    let c = region(polygon(&[[0.0, 0.0], [40.0, 0.0], [40.0, 6.0], [6.0, 6.0], [6.0, 24.0], [40.0, 24.0], [40.0, 30.0], [0.0, 30.0]]), vec![])?;
    // the section in (x, z), its plane square to y, extruded from y = 10 to y = -10
    let bracket = extrude(&c, &frame([0.0, 10.0, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])?, 0.0, 20.0)?;
    cut(&bracket, &zcyl(28.0, 0.0, 4.0, 15.0, 31.0)?)
}
