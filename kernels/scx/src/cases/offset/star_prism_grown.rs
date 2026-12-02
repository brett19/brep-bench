use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let pts: Vec<[f64; 2]> = (0..10)
        .map(|k| {
            let (r, a) = (if k % 2 == 0 { 10.0 } else { 5.0 }, (90.0 + 36.0 * f64::from(k)).to_radians());
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    grow_round(&prism(polygon(&pts), 2.0)?, 0.5)
}
