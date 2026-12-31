//! The engine is no point.  Its flanks, its top, its oil pan and its timing end
//! stand 0.3-0.8 m apart, each gives off its own part of the noise
//! (`MetalOut::face`), and the ways from them to an ear differ by a wave and
//! more from 500 Hz up.  Nothing is added here: the parts sum to `MetalOut::block`.

use crate::scene::Feed;
use v2_base::bus::{FACES, FRONT, LEFT, RIGHT, SUMP, TOP};
use v2_base::rig::P3;
use v2_base::{Cfg, Rig};
use v2_metal::size::Size;

/// Middle of each face, car's frame (x right, y forward, z up).
pub fn places(cfg: &Cfg, rig: &Rig) -> [P3; FACES] {
    let size = Size::new(cfg, rig);
    let e = rig.engine_pos;
    // where the crank points: forward, backward behind the rear axle, and across
    // the car, timing end to the right, as most transverse engines sit
    let (ahead, side): ([f64; 2], [f64; 2]) = match cfg.engine_layout.as_str() {
        _ if size.transverse => ([1.0, 0.0], [0.0, -1.0]),
        "rear" => ([0.0, -1.0], [-1.0, 0.0]),
        _ => ([0.0, 1.0], [1.0, 0.0]),
    };
    // a flank's sound comes from all over it, so its middle and not its edge
    // counts; 0.45 of the size away from the engine's own middle
    let at = |along: f64, across: f64, up: f64| -> P3 {
        [
            e[0] + along * ahead[0] + across * side[0],
            e[1] + along * ahead[1] + across * side[1],
            (e[2] + up).max(0.12),
        ]
    };
    let mut p = [e; FACES];
    p[LEFT] = at(0.0, -0.45 * size.width, 0.0);
    p[RIGHT] = at(0.0, 0.45 * size.width, 0.0);
    p[TOP] = at(0.0, 0.0, 0.45 * size.height);
    p[SUMP] = at(0.0, 0.0, -0.45 * size.height);
    p[FRONT] = at(0.5 * size.length, 0.0, 0.0);
    p
}

/// Puts the faces in the place of the engine as one point.
pub fn spread(sources: Vec<(Feed, P3)>, cfg: &Cfg, rig: &Rig) -> Vec<(Feed, P3)> {
    let places = places(cfg, rig);
    let mut all = Vec::with_capacity(sources.len() + FACES);
    for (feed, at) in sources {
        if feed == Feed::Block {
            all.push((Feed::Shake, at));
            all.extend(places.iter().enumerate().map(|(i, p)| (Feed::Face(i), *p)));
        } else {
            all.push((feed, at));
        }
    }
    all
}
