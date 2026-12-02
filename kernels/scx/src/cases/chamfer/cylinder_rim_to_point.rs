use crate::kit::*;
use crate::kit_chamfer::*;

/// The top rim chamfered 5 on both faces, the top shrinking to its centre.
pub fn build() -> R<Brep> {
    let body = zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?;
    let rim = on_zcircle(&body, 10.0, 5.0);
    chamfer(&body, rim, 5.0)
}
