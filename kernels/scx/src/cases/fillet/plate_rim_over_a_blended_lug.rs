use crate::kit::*;
use crate::kit_fillet::*;

/// The plate's corners rounded 10, the lug joined, its joins rounded 8, then the bottom rim rounded 2.
pub fn build() -> R<Brep> {
    let up = |x: f64, y: f64| [x, y, 6.5];
    let plate = boxed([-40.0, -25.0, 0.0], [40.0, 25.0, 13.0])?;
    let corners = edges_at(&plate, &[up(-40.0, -25.0), up(40.0, -25.0), up(-40.0, 25.0), up(40.0, 25.0)])?;
    let plate = fillet(&plate, corners, 10.0)?;
    let b = union(&plate, &zcyl(0.0, 25.0, 9.0, 0.0, 13.0)?)?;
    let b = fillet(&b, edges_at(&b, &[up(-9.0, 25.0), up(9.0, 25.0)])?, 8.0)?;
    fillet(&b, at_height(&b, 0.0), 2.0)
}
