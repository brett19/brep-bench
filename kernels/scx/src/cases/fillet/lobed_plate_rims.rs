use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    // six lobes of radius 8 about the points 40 from the axis at 0, 60, ..., 300 degrees, and
    // between them six hollows of radius 30, each tangent to the lobes either side
    let d = 20.0 * 3.0_f64.sqrt() + 6.0 * 29.0_f64.sqrt();
    let at = |r: f64, deg: f64| {
        let a = f64::to_radians(deg);
        [r * a.cos(), r * a.sin()]
    };
    let touch = |lobe: [f64; 2], hollow: [f64; 2]| {
        [lobe[0] + 8.0 * (hollow[0] - lobe[0]) / 38.0, lobe[1] + 8.0 * (hollow[1] - lobe[1]) / 38.0]
    };
    let mut plan = Vec::new();
    for k in 0..6 {
        let deg = 60.0 * f64::from(k);
        let (lobe, after, next) = (at(40.0, deg), at(d, deg + 30.0), at(40.0, deg + 60.0));
        let e = touch(lobe, after);
        plan.push(arc(lobe, touch(lobe, at(d, deg - 30.0)), e, true));
        plan.push(arc(after, e, touch(next, after), false));
    }
    let b = prism(plan, 0.0, 12.0)?;
    let mut rims = at_height(&b, 0.0);
    rims.extend(at_height(&b, 12.0));
    fillet(&b, rims, 1.0)
}
