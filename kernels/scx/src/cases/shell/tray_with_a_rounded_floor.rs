use crate::kit::*;
use crate::kit_shell::*;
use crate::params::param;

/// The block's four upright edges and the four edges of its floor rounded in one blend, then
/// shelled open at the top.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 20.0), param("width", 14.0), param("height", 10.0));
    let (round, t) = (param("round", 2.0), param("thickness", 1.0));
    let b = boxed([0.0; 3], [l, w, h])?;
    let m = h / 2.0;
    let mids = [
        [0.0, 0.0, m],
        [l, 0.0, m],
        [l, w, m],
        [0.0, w, m],
        [l / 2.0, 0.0, 0.0],
        [l, w / 2.0, 0.0],
        [l / 2.0, w, 0.0],
        [0.0, w / 2.0, 0.0],
    ];
    let edges = edges_mid(&b, |p| mids.iter().any(|q| (0..3).all(|k| near(p[k], q[k]))));
    let tray = fillet(&b, edges, round)?;
    shell(&tray, &[[l / 2.0, w / 2.0, h]], -t, Join::Extend)
}
