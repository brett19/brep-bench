use crate::kit::*;

/// The two top edges along x chamfered 2 on both faces, meeting in a ridge.
pub fn build() -> R<Brep> {
    let body = boxed([0.0; 3], [10.0, 4.0, 6.0])?;
    let top = edges_mid(&body, |m| near(m[2], 6.0) && near(m[0], 5.0));
    chamfer(&body, top, 2.0)
}
