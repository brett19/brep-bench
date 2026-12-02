use crate::kit::*;
use crate::kit_sweep::*;

/// The vaulted block in common with itself turned a quarter turn about the z axis.
pub fn build() -> R<Brep> {
    let first = super::vault_tangent_plane::vault()?;
    let second = turned(&first, [0.0; 3], [0.0, 0.0, 1.0], FRAC_PI_2)?;
    common(&first, &second)
}
