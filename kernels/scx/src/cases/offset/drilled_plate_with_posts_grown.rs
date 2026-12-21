use crate::kit::*;
use crate::kit_offset::*;
use crate::params::{count, param};

/// The plate drilled by the first `bores` of the row, the other `posts` stood on its top as one
/// with it, and the whole grown round.
pub fn build() -> R<Brep> {
    let (l, w, t) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let (bores, posts) = (count("bores", 1), count("posts", 0));
    let (r, growth) = (param("radius", 3.0), param("growth", 1.0));
    let (pitch, rise) = (param("pitch", 12.0), param("rise", 2.0));
    let n = bores + posts;
    let at = |k: usize| (k as f64 - (n as f64 - 1.0) / 2.0) * pitch;
    let mut plate = boxed([-l / 2.0, -w / 2.0, 0.0], [l / 2.0, w / 2.0, t])?;
    for k in 0..bores {
        plate = cut(&plate, &zcyl(at(k), 0.0, r, -1.0, t + 1.0)?)?;
    }
    for k in bores..n {
        plate = union(&plate, &zcyl(at(k), 0.0, r, t, t + rise)?)?;
    }
    grow_round(&plate, growth)
}
