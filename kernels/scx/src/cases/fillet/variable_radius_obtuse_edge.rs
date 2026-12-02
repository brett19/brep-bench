use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let hex: Vec<[f64; 2]> = (0..6)
        .map(|k| {
            let a = f64::to_radians(60.0 * f64::from(k));
            [6.0 * a.cos(), 6.0 * a.sin()]
        })
        .collect();
    let b = prism(polygon(&hex), 0.0, 10.0)?;
    let e = edges_at(&b, &[[6.0, 0.0, 5.0]])?;
    blend(&b, &[law_round(&b, e, [6.0, 0.0, 0.0], 1.0, 4.0)?])
}
