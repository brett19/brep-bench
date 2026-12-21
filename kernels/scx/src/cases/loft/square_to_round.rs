use crate::kit::*;
use crate::kit_sweep::*;

/// scx's hull loft (the sheet-metal transition: flat triangles and oblique cones).
pub fn build() -> R<Brep> {
    square_to_round(20.0, 15.0, 30.0)
}

pub fn square_to_round(half: f64, r: f64, h: f64) -> R<Brep> {
    let foot = section(at([0.0; 3]), polygon(&[[-half, -half], [half, -half], [half, half], [-half, half]]));
    let top = section(at([0.0, 0.0, h]), circle(0.0, 0.0, r));
    Ok(with_cx(|cx| scx_make::loft::loft_hull(&[foot, top], cx))?.body)
}
