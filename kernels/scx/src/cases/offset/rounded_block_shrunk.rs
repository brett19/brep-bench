use crate::kit::*;
use crate::kit_offset::*;
use crate::params::param;

/// The block with every edge rounded (where `round` is more than nothing), every face moved in
/// by `shrink`, the moved faces extended until they meet.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let (round, shrink) = (param("round", 1.0), param("shrink", 2.0));
    let mut block = boxed([0.0; 3], [l, w, h])?;
    if round > 0.0 {
        block = fillet(&block, all_edges(&block), round)?;
    }
    grow_sharp(&block, -shrink)
}
