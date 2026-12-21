use crate::kit::*;
use crate::kit_shell::*;
use crate::params::param;

/// The four sides drafted 90 − `slope` degrees toward the pull +z, about z = `neutral`.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 20.0), param("width", 12.0), param("height", 10.0));
    let (neutral, slope) = (param("neutral", 0.0), param("slope", 85.0));
    let b = boxed([0.0; 3], [l, w, h])?;
    let m = h / 2.0;
    draft(&b, &[[0.0, w / 2.0, m], [l, w / 2.0, m], [l / 2.0, 0.0, m], [l / 2.0, w, m]], neutral, 90.0 - slope, false)
}
