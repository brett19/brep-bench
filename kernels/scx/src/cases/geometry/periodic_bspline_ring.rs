use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse("scx's revolve turns lines, arcs, circles and ellipse arcs only (a cubic Bezier span is refused as a segment kind not swept yet), and its NURBS solids close only between two poles, so the periodic B-spline section cannot be turned")
}
