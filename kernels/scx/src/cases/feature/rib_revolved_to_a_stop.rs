use crate::kit::*;

/// scx's revolve turns by an angle, not up to a face, so the rib is turned the 120 degrees to
/// the stop's face, and the hub, stop and rib are joined.
pub fn build() -> R<Brep> {
    let hub = zcyl(0.0, 0.0, 10.0, 0.0, 10.0)?;
    let wedge = revolve(&rect(0.0, 0.0, 25.0, 10.0)?, &xz(), Some((120f64.to_radians(), 135f64.to_radians())))?;
    let rib = revolve_z(&rect(5.0, 0.0, 20.0, 4.0)?, 120.0)?;
    boolean_all(&hub, &[wedge, rib], BooleanOp::Union)
}
