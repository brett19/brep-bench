use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let block = cut(&boxed([-10.0, -5.0, 0.0], [10.0, 5.0, 10.0])?, &zcyl(0.0, 0.0, 2.0, -1.0, 11.0)?)?;
    let mut rims = rim(&block, 10.0, 2.0);
    rims.extend(rim(&block, 0.0, 2.0));
    let block = fillet(&block, rims, 1.0)?;
    delete_at(&block, &[rz(3.0 - r2, 9.0 + r2), rz(3.0 - r2, 1.0 - r2)])
}
