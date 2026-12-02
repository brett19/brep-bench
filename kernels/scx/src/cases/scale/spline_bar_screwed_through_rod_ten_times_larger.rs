use crate::kit::*;
use crate::kit_misc::*;

/// The bar: the periodic cubic B-spline section (as its Bezier spans) extruded from y = -80 to
/// 80; it is screwed about z from -90 to 1350 degrees, rising 60 a turn, and cut from the rod.
pub fn build() -> R<Brep> {
    let pts = [[35.0, 0.0], [45.0, -15.0], [80.0, -15.0], [120.0, -10.0], [120.0, 10.0], [80.0, 15.0], [45.0, 15.0]];
    let section = region(periodic_spans(&pts, 3)?, vec![])?;
    // the section's plane is y = 0, its x the world's x, its y the world's z; extruded along -y
    let f = frame([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])?;
    let bar = extrude(&section, &f, -80.0, 80.0)?;
    let start = moved(&bar, &Affine::rotation(p3([0.0; 3]), v3([0.0, 0.0, 1.0]), (-90f64).to_radians())?)?;
    let start = slid(&start, [0.0, 0.0, -15.0])?;
    let tool = sweep_body(&start, &screw_motion([0.0; 3], [0.0, 0.0, 1.0], 1440.0, 60.0))?;
    cut(&zcyl(0.0, 0.0, 50.0, 0.0, 200.0)?, &tool)
}
