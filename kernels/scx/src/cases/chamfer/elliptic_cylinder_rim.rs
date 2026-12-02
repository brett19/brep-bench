use crate::kit::*;
use crate::kit_chamfer::*;

/// The prism on the ellipse, its top rim chamfered 2 on both faces.
pub fn build() -> R<Brep> {
    let body = extrude(&region(ellipse(0.0, 0.0, 10.0, 6.0), vec![])?, &at([0.0; 3]), 0.0, 8.0)?;
    let rim = edges_mid(&body, |m| near(m[2], 8.0));
    chamfer(&body, rim, 2.0)
}
