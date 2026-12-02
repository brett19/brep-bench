use crate::kit::*;
use crate::kit_chamfer::*;

/// The plate less the elliptic prism through it; the hole's top rim chamfered 1 on both faces.
pub fn build() -> R<Brep> {
    let plate = boxed([-15.0, -10.0, 0.0], [15.0, 10.0, 4.0])?;
    let hole = extrude(&region(ellipse(0.0, 0.0, 6.0, 3.0), vec![])?, &at([0.0; 3]), -1.0, 5.0)?;
    let body = cut(&plate, &hole)?;
    let rim = edges_mid(&body, |m| near(m[2], 4.0) && m[0].abs() <= 6.01 && m[1].abs() <= 3.01);
    chamfer(&body, rim, 1.0)
}
