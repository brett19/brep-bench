use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse(
        "a G2 blend whose section is the case's quartic Bézier: scx_blend's G2 section (Section::Smooth) is its own \
         rational curve of degree 7, fixed by equal area or by its middle radius, and with the feet 3 from the edge and \
         the quartic's middle radius sqrt 2 it is another curve (it leaves 1993.77, not 1991); no section takes given control points",
    )
}
