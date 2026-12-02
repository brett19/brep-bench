use crate::kit::*;
use crate::kit_sweep::*;
use scx_make::loft::{Spiral, loft_spirals};

/// The rectangle at its foot and at its top, its corners held to the four helices (scx's loft on
/// spiral guides).
pub fn build() -> R<Brep> {
    twisted(&[[-20.0, -0.2], [20.0, -0.2], [20.0, 0.2], [-20.0, 0.2]], 60.0, TAU, 1.0, 1)
}

/// The loft of `base` turned by `turn` and scaled to `scale` over the height `h`, its corners on
/// spirals, through `steps + 1` of its sections (each `base` turned and scaled in proportion).
pub fn twisted(base: &[[f64; 2]], h: f64, turn: f64, scale: f64, steps: usize) -> R<Brep> {
    let at_ = |f: f64| {
        let k = 1.0 + (scale - 1.0) * f;
        let (c, s) = ((turn * f).cos() * k, (turn * f).sin() * k);
        let p: Vec<[f64; 2]> = base.iter().map(|p| [c * p[0] - s * p[1], s * p[0] + c * p[1]]).collect();
        section(at([0.0, 0.0, h * f]), polygon(&p))
    };
    let sections: Vec<Section> = (0..=steps).map(|i| at_(i as f64 / steps as f64)).collect();
    let spirals: Vec<Spiral> = base
        .iter()
        .map(|p| {
            let (r, a) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
            Spiral { axis: at([0.0; 3]), radius: [r, r * scale], angle: [a, a + turn], height: [0.0, h] }
        })
        .collect();
    let made = loft_spirals(
        &sections,
        &Loft::new(),
        &spirals,
        RailFit::Scale,
        tol(2e-5)?,
        &doc(),
        &mut Budget::unlimited(),
        &Stop::new(),
    )?;
    Ok(made.body)
}
