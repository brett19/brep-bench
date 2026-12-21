use crate::kit::*;

/// The torus (seam in the plane x = 0 on the side y > 0) less a block standing on the plane
/// 3x - 4z = 0, reaching past the torus.
pub fn build() -> R<Brep> {
    let t = Ok::<_, Refusal>(made(|cx| Ok(scx_make::torus(&frame([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])?, mm(50000.0), mm(30000.0), cx)?))?.body)?;
    // the block's floor is the plane, its x axis up the plane along (4, 0, 3)/5, its z the normal (-3, 0, 4)/5
    let f = frame([-160000.0 * 0.8, -100000.0, -160000.0 * 0.6], [-0.6, 0.0, 0.8], [0.8, 0.0, 0.6])?;
    let above = block_in(&f, [320000.0, 200000.0, 200000.0])?;
    cut(&t, &above)
}
