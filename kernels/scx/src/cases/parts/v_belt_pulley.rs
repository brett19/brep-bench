use crate::kit::*;

/// The hub, rim and bore turned from their section, less the groove's triangle turned.
pub fn build() -> R<Brep> {
    let body = region(polygon(&[[6.0, -14.0], [12.0, -14.0], [12.0, -9.0], [28.0, -9.0], [28.0, 9.0], [12.0, 9.0], [12.0, 14.0], [6.0, 14.0]]), vec![])?;
    let groove = region(polygon(&[[22.0, 0.0], [29.0, -5.0], [29.0, 5.0]]), vec![])?;
    cut(&revolve_z(&body, 360.0)?, &revolve_z(&groove, 360.0)?)
}
