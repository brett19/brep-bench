use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse("scx_make::sweep_solid moves a body only by a slide, a turn, a screw, two of those run together, or a path of such pieces, and scx_make::sweep carries a profile only along lines, arcs and helices: scx has no motion along a Bezier curve, so neither the ball's sweep nor the tube about its centre's path can be built")
}
