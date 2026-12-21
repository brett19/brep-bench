use crate::kit::*;
use crate::kit_edit::*;
use crate::params::{count, param};

/// The row of holes cut one after another, then the walls of the first `deleted` deleted.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let (n, deleted) = (count("count", 1), count("deleted", 1));
    let (r, pitch) = (param("radius", 3.0), param("pitch", 8.0));
    let centre = |k: usize| l / 2.0 + (k as f64 - (n as f64 - 1.0) / 2.0) * pitch;
    let mut block = boxed([0.0; 3], [l, w, h])?;
    for k in 0..n {
        block = cut(&block, &zcyl(centre(k), w / 2.0, r, -1.0, h + 1.0)?)?;
    }
    let s = std::f64::consts::FRAC_1_SQRT_2 * r;
    let walls: Vec<[f64; 3]> = (0..deleted).map(|k| [centre(k) - s, w / 2.0 + s, h / 2.0]).collect();
    delete_at(&block, &walls)
}
