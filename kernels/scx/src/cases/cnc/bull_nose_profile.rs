use crate::kit::*;
use crate::kit_misc::*;

/// The bull-nose mill (its section turned: the flat end to radius 2.5, the corner's quarter
/// circle of radius 1.5, the side at radius 4 up to 25) run round the flower at three depths,
/// each move swept and cut from the plate in turn (`machined`).
pub fn build() -> R<Brep> {
    let plate = boxed([0.0, 0.0, -16.0], [120.0, 120.0, 0.0])?;
    let section = solid_region(vec![
        ln([0.0, 0.0], [2.5, 0.0]),
        arc([2.5, 1.5], [2.5, 0.0], [4.0, 1.5], true),
        ln([4.0, 1.5], [4.0, 25.0]),
        ln([4.0, 25.0], [0.0, 25.0]),
        ln([0.0, 25.0], [0.0, 0.0]),
    ])?;
    let mill = |t: [f64; 3]| turned_tool(&section, t);
    let c = [60.0, 60.0];
    let pt = |r: f64, deg: f64| [c[0] + r * deg.to_radians().cos(), c[1] + r * deg.to_radians().sin()];
    let lobe = |k: usize| pt(30.0, 60.0 * k as f64);
    let valley = |k: usize| pt(40.0, 30.0 + 60.0 * k as f64);
    let ang = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
    // the turn from one direction to another about a center, taken the short way or the long
    let sweep = |from: f64, to: f64, ccw: bool| {
        let mut s = to - from;
        if ccw { while s <= 0.0 { s += 360.0 } } else { while s >= 0.0 { s -= 360.0 } }
        s
    };
    let mut lap = Vec::new();
    let mut dir = 0.0; // the tip's direction from the current lobe's center
    for k in 0..6 {
        let (l, v, l2) = (lobe(k), valley(k), lobe((k + 1) % 6));
        let out = ang(l, v); // the tangent point with the valley lies toward its center
        lap.push(Move::Arc { centre: l, deg: sweep(dir, out, true) });
        // round the valley clockwise, from the side of lobe k to the side of lobe k + 1
        lap.push(Move::Arc { centre: v, deg: sweep(ang(v, l), ang(v, l2), false) });
        dir = ang(l2, v);
    }
    lap.push(Move::Arc { centre: lobe(0), deg: sweep(dir, 0.0, true) });
    let mut moves = Vec::new();
    for z in [-4.0, -8.0, -10.0] {
        moves.push(Move::To([102.0, 60.0, z]));
        moves.extend(lap.iter().copied());
    }
    moves.push(Move::To([102.0, 60.0, 5.0]));
    machined(&plate, &mill, [102.0, 60.0, 5.0], &moves)
}
