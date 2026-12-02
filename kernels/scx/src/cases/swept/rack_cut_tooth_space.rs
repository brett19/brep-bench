use crate::kit::*;
use crate::kit_swept::*;

/// Seen from the blank, the rack at roll phi is slid by -20 phi along z (rolling its pitch
/// line on the pitch circle) and turned by -phi about y; phi from -60 to 60 degrees. The rack
/// is first carried to its place at -60 degrees; from there the motion is the slide along z as
/// that start turn carries it, with the turn about y, as one composed motion.
pub fn build() -> R<Brep> {
    let tooth = region(polygon(&[[18.0, -0.842856], [24.0, -3.026666], [24.0, 3.026666], [18.0, 0.842856]]), vec![])?;
    // drawn in (x, z): the frame whose z axis is -y, so the prism runs from y = -2 to 8
    let tooth = extrude(&tooth, &frame([0.0; 3], [0.0, -1.0, 0.0], EX)?, -8.0, 2.0)?;
    let phi0: f64 = -60.0;
    let start = turned(&moved(&tooth, &Affine::translation(v3([0.0, 0.0, -20.0 * phi0.to_radians()])))?, [0.0; 3], EY, -phi0)?;
    let along_z = Affine::rotation(p3([0.0; 3]), v3(EY), (-phi0).to_radians())?.apply_vec(v3(UP));
    let run: f64 = 120.0;
    let slide = Steady::Slide(along_z * (-20.0 * run.to_radians()));
    let cutter = swept(&start, composed(slide, s_turn([0.0; 3], EY, -run)))?;
    cut_big(&cyl([0.0; 3], EY, 22.0, 6.0)?, &cutter)
}
