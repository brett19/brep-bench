use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let ring = vec![
        arc([6.0, 0.0], [8.0, 0.0], [4.0, 0.0], true),
        arc([6.0, 0.0], [4.0, 0.0], [8.0, 0.0], true),
    ];
    let b = revolve_z(&region(ring, vec![])?, 180.0)?;
    shell(&b, &[[6.0, 0.0, 1.0], [-6.0, 0.0, 1.0]], -0.5, Join::Extend)
}
