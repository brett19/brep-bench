use crate::kit::*;
use crate::kit_chamfer::*;
use scx_surface::blend::{LawRound, Measure, Section};

/// The half cylinder x >= 0; its curved top rim chamfered with a distance growing linearly
/// from 1 at (0, -5, 6) to 2 at (0, 5, 6). scx has no chamfer-distance law, so the chamfer is
/// asked as the chord whose width varies by the law: the faces meet square, so a chord of
/// width d√2 is the chamfer of distance d on both.
pub fn build() -> R<Brep> {
    let half = vec![
        Segment::arc(p2(0.0, 0.0), p2(0.0, -5.0), p2(0.0, 5.0), scx_num::frame::Sense::Forward),
        Segment::line(p2(0.0, 5.0), p2(0.0, -5.0)),
    ];
    let body = extrude(&region(half, vec![])?, &at([0.0; 3]), 0.0, 6.0)?;
    let rim = edges_mid(&body, |m| near(m[2], 6.0) && m[0] > 1.0);
    let from = vertex_at(&body, [0.0, -5.0, 6.0])?;
    let s = 2.0_f64.sqrt();
    let law = scx_blend::EdgeLaw::new(Measure::ChordWidth, LawRound::CrossSection, &[mm(s), mm(2.0 * s)], from)?;
    blend(&body, &[BlendAsk { edges: rim, size: Size::Law(std::sync::Arc::new(law)), section: Section::Chord }])
}
