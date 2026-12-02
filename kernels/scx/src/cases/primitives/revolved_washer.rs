use crate::kit::*;

pub fn build() -> R<Brep> {
    revolve_z(&rect(6.0, 0.0, 10.0, 4.0)?, 360.0)
}
