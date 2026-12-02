use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse("scx's sweep takes paths of lines, circular arcs and helices only (scx_make::Piece); a cubic Bézier path is not a piece, and no other operation carries a section along a spline")
}
