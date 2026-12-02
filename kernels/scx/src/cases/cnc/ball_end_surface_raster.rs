use crate::kit::*;
use crate::kit_misc::*;

/// The ball-end mill (a half ball of radius 3 under a cylinder to 30 above its tip) run through
/// the 41 zigzag passes over f(x, y) = -5 + 4 sin(pi x/50) sin(pi y/40), each straight move
/// swept and cut from the plate in turn (`machined`).
pub fn build() -> R<Brep> {
    let plate = boxed([0.0, 0.0, -20.0], [100.0, 80.0, 0.0])?;
    let section = solid_region(vec![
        arc([0.0, 3.0], [0.0, 0.0], [3.0, 3.0], true),
        ln([3.0, 3.0], [3.0, 30.0]),
        ln([3.0, 30.0], [0.0, 30.0]),
        ln([0.0, 30.0], [0.0, 0.0]),
    ])?;
    let mill = |t: [f64; 3]| turned_tool(&section, t);
    let f = |x: f64, y: f64| -5.0 + 4.0 * (PI * x / 50.0).sin() * (PI * y / 40.0).sin();
    let mut moves = Vec::new();
    for j in 0..=40 {
        let y = 2.0 * j as f64;
        for i in 0..=22 {
            let i = if j % 2 == 0 { i } else { 22 - i };
            let x = -5.0 + 5.0 * i as f64;
            moves.push(Move::To([x, y, f(x, y)]));
        }
    }
    moves.push(Move::To([-5.0, 80.0, 5.0]));
    machined(&plate, &mill, [-5.0, 0.0, 5.0], &moves)
}
