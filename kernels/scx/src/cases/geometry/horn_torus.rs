use crate::kit::*;

/// The disk (x - 5)^2 + z^2 <= 25, touching the axis, turned a whole turn about z.
pub fn build() -> R<Brep> {
    revolve_z(&region(circle(5.0, 0.0, 5.0), vec![])?, 360.0)
}
