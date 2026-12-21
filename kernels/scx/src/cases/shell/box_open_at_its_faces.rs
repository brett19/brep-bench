use crate::kit::*;
use crate::kit_shell::*;
use crate::params::{count, param};

/// Opened at the first `open` of the top, front, right, back and left.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let (n, t) = (count("open", 1), param("thickness", 1.0));
    let b = boxed([0.0; 3], [l, w, h])?;
    let faces = [
        [l / 2.0, w / 2.0, h],
        [l / 2.0, 0.0, h / 2.0],
        [l, w / 2.0, h / 2.0],
        [l / 2.0, w, h / 2.0],
        [0.0, w / 2.0, h / 2.0],
    ];
    shell(&b, &faces[..n.min(5)], -t, Join::Extend)
}
