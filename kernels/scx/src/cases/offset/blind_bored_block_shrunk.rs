use crate::kit::*;
use crate::kit_offset::*;
use crate::params::param;

/// The block, its edges rounded where `fillet` is more than nothing, bored, and shrunk: every
/// face moved in, the gap that opens at the bore's floor rim joined round.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (f, shrink) = (param("fillet", 0.0), param("shrink", 1.0));
    let (dia, depth) = (param("diameter", 6.0), param("depth", 7.0));
    let mut block = boxed([-l / 2.0, -w / 2.0, 0.0], [l / 2.0, w / 2.0, h])?;
    if f > 0.0 {
        block = fillet(&block, all_edges(&block), f)?;
    }
    let bored = cut(&block, &zcyl(0.0, 0.0, dia / 2.0, h - depth, h + 1.0)?)?;
    grow_round(&bored, -shrink)
}
