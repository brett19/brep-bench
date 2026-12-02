use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse("scx_make::sweep_solid's screw has a constant pitch, and its path of pieces joins steady motions only: scx has no motion whose lead grows with the turn (rise 6s + 0.3s^2)")
}
