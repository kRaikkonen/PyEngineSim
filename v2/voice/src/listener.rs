//! What reaches the ear, from wherever it is.

use crate::cabin::Cabin;
use crate::place::Around;
use crate::scene::{Ears, Scene, LAYERS};
use crate::{View, VIEWS};
use v2_base::{Body, Bus, Cfg, Rig};

enum Seat {
    /// a closed cabin
    Shut(Box<Cabin>),
    /// a single-seater: the open air at the roll hoop, and the structure the
    /// microphone is bolted to
    Hoop(Box<Scene>, Box<crate::shell::Shell>),
}

pub struct Listener {
    chase: Scene,
    bay: Scene,
    seat: Seat,
    around: Around,
    view: View,
    from: View,
    /// 1 = settled in `view`; below, still fading over from `from`
    fade: f32,
    fade_step: f32,
}

impl Listener {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Listener {
        let seat = if rig.body == Body::Formula {
            Seat::Hoop(
                Box::new(Scene::new(cfg, rig, View::Cabin, sr)),
                Box::new(crate::shell::Shell::new(cfg, rig, sr)),
            )
        } else {
            Seat::Shut(Box::new(Cabin::new(cfg, rig, sr)))
        };
        Listener {
            chase: Scene::new(cfg, rig, View::Chase, sr),
            bay: Scene::new(cfg, rig, View::Bay, sr),
            seat,
            around: Around::new(cfg, rig, sr),
            view: View::Chase,
            from: View::Chase,
            fade: 1.0,
            fade_step: (1.0 / (0.06 * sr)) as f32,
        }
    }

    /// Move the ear; the old place fades out while the new one fades in.
    pub fn set_view(&mut self, v: View) {
        if v == self.view {
            return;
        }
        if v != self.from || self.fade >= 1.0 {
            // it was not running: what its delay lines hold is old
            self.clear(v);
        }
        // a change of mind in mid-fade turns the fade round, without a jump;
        // a third place cuts the oldest one short
        self.fade = if v == self.from && self.fade < 1.0 { 1.0 - self.fade } else { 0.0 };
        self.from = self.view;
        self.view = v;
    }
    /// 0 the open road, 1 a street, 2 a tunnel, 3 a car park: see place.rs.
    pub fn set_place(&mut self, place: usize) {
        self.around.go(place);
    }
    pub fn start_in(&mut self, place: usize) {
        self.around.start(place);
        self.chase.set_road(self.around.road());
    }
    pub fn place(&self) -> usize {
        self.around.place()
    }
    pub fn view(&self) -> View {
        self.view
    }
    /// 0..1, how far the present view has faded in.
    pub fn arrived(&self) -> f32 {
        self.fade
    }
    pub fn came_from(&self) -> View {
        self.from
    }

    fn clear(&mut self, v: View) {
        match (v, &mut self.seat) {
            (View::Chase, _) => self.chase.clear(),
            (View::Bay, _) => self.bay.clear(),
            (View::Cabin, Seat::Shut(c)) => c.clear(),
            (View::Cabin, Seat::Hoop(s, b)) => {
                s.clear();
                b.clear();
            }
        }
    }

    #[inline]
    fn hear(&mut self, v: View, bus: &Bus) -> Ears {
        let here = (!self.around.idle()).then(|| self.around.hear(v));
        let mut o = match (v, &mut self.seat) {
            (View::Chase, _) => self.chase.step(bus),
            (View::Bay, _) => self.bay.step(bus),
            (View::Cabin, Seat::Shut(c)) => return c.step_in(bus, here),
            (View::Cabin, Seat::Hoop(s, b)) => {
                let mut o = s.step(bus);
                let m = b.struck(bus);
                o[crate::scene::METAL][0] += m[0];
                o[crate::scene::METAL][1] += m[1];
                o
            }
        };
        if let Some(h) = here {
            for (a, b) in o.iter_mut().flatten().zip(h.iter().flatten()) {
                *a += b;
            }
        }
        o
    }

    /// The walls round the car, once a sample whoever listens.
    #[inline]
    fn surround(&mut self, bus: &Bus) {
        if !self.around.idle() {
            let bay = |v: View| (v == View::Bay) as u8 as f32;
            self.around.step(bus, bay(self.from) + self.fade * (bay(self.view) - bay(self.from)));
            self.chase.set_road(self.around.road());
        }
    }

    /// All three places at once (for measuring only).
    pub fn everywhere(&mut self, bus: &Bus) -> [Ears; 3] {
        self.surround(bus);
        VIEWS.map(|v| self.hear(v, bus))
    }
    pub fn clear_all(&mut self) {
        VIEWS.iter().for_each(|v| self.clear(*v));
        self.around.clear();
        self.chase.set_road(self.around.road());
        self.fade = 1.0;
    }

    /// The four layers at the two ears, Pa.  During a change of place, both
    /// places, already weighted by the fade.
    #[inline]
    pub fn step_layers(&mut self, bus: &Bus) -> Ears {
        self.step_scaled(bus, 1.0, 1.0)
    }

    /// As `step_layers`, with each place's own playback gain.
    #[inline]
    pub fn step_scaled(&mut self, bus: &Bus, gain: f32, gain_from: f32) -> Ears {
        self.surround(bus);
        let mut o = self.hear(self.view, bus);
        if self.fade < 1.0 {
            self.fade = (self.fade + self.fade_step).min(1.0);
            let old = self.hear(self.from, bus);
            // equal power: the two places are hardly correlated
            let a = self.fade * std::f32::consts::FRAC_PI_2;
            let (g, h) = (a.sin() * gain, a.cos() * gain_from);
            for l in 0..LAYERS {
                for e in 0..2 {
                    o[l][e] = g * o[l][e] + h * old[l][e];
                }
            }
        } else if gain != 1.0 {
            o.iter_mut().flatten().for_each(|x| *x *= gain);
        }
        o
    }

    /// Pressure at the two ears, Pa.
    pub fn step(&mut self, bus: &Bus) -> [f32; 2] {
        let o = self.step_layers(bus);
        [0, 1].map(|e| o.iter().map(|l| l[e]).sum())
    }
}
