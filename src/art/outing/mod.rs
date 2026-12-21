//! Cut-paper city scenes in the card's 1000 x 600 safe area. The clock
//! only moves scenery. Selection and progress are taken from the same
//! puzzle the player hears. A still shows the objects in working position.
mod harbour;
mod pacific;
mod winter;
use super::{
    bulbs,
    cards::{note, oval},
    district::peak,
    frame, ocean, sky, skyline, star, City, Color, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use crate::adventure::{Adventure, Card, Model, Task};
pub(super) use harbour::model;
use std::f32::consts::TAU;
use City::*;

const OAK: Color = [119, 56, 53];
const HONEY: Color = [211, 124, 60];
const GREEN: Color = [21, 99, 94];
const ICE: Color = [149, 215, 225];
const PURPLE: Color = [70, 52, 97];
const PEACH: Color = [246, 168, 125];
const UMBER: Color = [164, 87, 71];

struct View<'a> {
    city: City,
    job: Option<&'a Adventure>,
    card: Option<Card>,
    t: f32,
}
impl View<'_> {
    fn at(&self) -> usize {
        self.job.map_or(0, Adventure::index)
    }
    fn step(&self) -> usize {
        self.job.map_or(99, Adventure::depth)
    }
    fn pick(&self, n: usize) -> Option<u8> {
        self.job.and_then(|j| j.choice(n))
    }
    fn set(&self, n: usize) -> usize {
        self.job.map_or(0, |j| j.setting(n))
    }
    fn focus(&self, s: &mut Scene, i: usize, x: f32, y: f32) {
        if self.card.is_none() && self.at() == i {
            flag(s, x, y, self.t)
        }
    }
}
fn flag(s: &mut Scene, x: f32, y: f32, t: f32) {
    let y = y + 4. * (t * 3.).sin();
    for (k, c) in [(18., INK), (12., IVORY), (6., GOLD)] {
        s.line((x - 24., y - 17.), (x, y), k, c);
        s.line((x + 24., y - 17.), (x, y), k, c);
    }
}
fn table(s: &mut Scene, y: f32) {
    s.rect(0., y, 1000., 600. - y, OAK);
    s.rect(0., y, 1000., 14., HONEY);
    for n in 0..4 {
        s.rect(0., y + 25. + 35. * n as f32, 1000., 5., [96, 45, 52]);
    }
}
fn box_tied(s: &mut Scene, x: f32, y: f32, k: f32, c: Color) {
    s.rect(x - 43. * k, y - 60. * k, 86. * k, 60. * k, c);
    s.rect(x - 48. * k, y - 71. * k, 96. * k, 16. * k, c);
    s.rect(x - 7. * k, y - 71. * k, 14. * k, 71. * k, GOLD);
    s.rect(x - 43. * k, y - 56. * k, 86. * k, 5. * k, INK);
    for d in [-1., 1.] {
        s.circle(x + 13. * d * k, y - 82. * k, 15. * k, GOLD);
        s.circle(x + 13. * d * k, y - 82. * k, 8. * k, INK);
    }
}
fn knit(s: &mut Scene, x: f32, y: f32, k: f32, coat: Color, skin: Color) {
    s.circle(x, y + 29. * k, 24. * k, coat);
    s.rect(x - 24. * k, y + 28. * k, 48. * k, 23. * k, coat);
    s.circle(x, y - 13. * k, 21. * k, coat);
    s.circle(x, y, 20. * k, skin);
    for dx in [-7., 7.] {
        s.circle(x + dx * k, y, 2.6 * k, INK)
    }
    s.line(
        (x - 4. * k, y + 8. * k),
        (x + 4. * k, y + 8. * k),
        2.5 * k,
        CRIMSON,
    );
    s.circle(x + 7. * k, y - 34. * k, 8. * k, IVORY);
    s.line(
        (x - 20. * k, y - 9. * k),
        (x + 20. * k, y - 9. * k),
        9. * k,
        IVORY,
    );
    s.line(
        (x - 17. * k, y + 18. * k),
        (x + 16. * k, y + 18. * k),
        9. * k,
        GOLD,
    );
}
fn fir(s: &mut Scene, x: f32, y: f32, k: f32) {
    s.rect(x - 6. * k, y - 36. * k, 12. * k, 36. * k, OAK);
    for i in 0..3 {
        let b = y - 93. * k - i as f32 * 25. * k;
        let r = (51. - i as f32 * 9.) * k;
        peak(s, x, b, r, 72. * k, GREEN);
        peak(s, x, b, r * 0.73, 52. * k, IVORY);
        for j in [-1., 0., 1.] {
            s.circle(
                x + j * 0.61 * r,
                b + 60. * k,
                4. * k,
                if j == 0. { GOLD } else { RED },
            );
        }
    }
    star(s, x, y - 144. * k, 11. * k);
}

pub(crate) fn outing(s: &mut Scene, a: &Adventure, t: f32) {
    paint(
        s,
        &View {
            city: a.city(),
            job: Some(a),
            card: a.scene().result(),
            t: t % 3600.,
        },
    );
}
pub(crate) fn reply(s: &mut Scene, card: Card) {
    if card.side().is_some() {
        return;
    }
    paint(
        s,
        &View {
            city: card.city(),
            job: None,
            card: Some(card),
            t: 0.,
        },
    );
}

fn paint(s: &mut Scene, v: &View) {
    if v.city == London {
        harbour::paint(s, v);
    } else {
        sky(s, v.t, v.city, None);
        skyline(s, v.city);
        if v.city.coastal() {
            ocean(s, v.t)
        } else {
            s.rect(0., 303., 1000., 297., [100, 138, 169]);
        }
        match v.city {
            Nairobi | CapeTown | Rio | BuenosAires => {
                super::southern::outing(s, v.city, [v.set(0) != 0, v.set(1) != 0], v.card)
            }
            Auckland | Wellington | Sydney | Tokyo | Manila | Vancouver | Honolulu => {
                pacific::paint(s, v)
            }
            _ => winter::paint(s, v),
        }
    }
    // Selected brass knobs use a pointer and a white rim as well as colour.
    if let Some(a) = v.job {
        if let Task::Rig(dials) = a.scene().task {
            for (i, dial) in dials.iter().enumerate() {
                let x = 410. + i as f32 * 180.;
                s.circle(x, 537., 45., INK);
                s.circle(x, 537., 38., if i == a.index() { IVORY } else { HONEY });
                s.circle(x, 537., 29., OAK);
                let step = |n: usize| {
                    let theta = TAU * (n as f32 / (dial.settings.len() - 1) as f32 - 0.5) * 0.55;
                    (theta.sin(), -theta.cos())
                };
                for n in 0..dial.settings.len() {
                    let (dx, dy) = step(n);
                    s.circle(x + 33. * dx, 537. + 33. * dy, 3., INK)
                }
                let (dx, dy) = step(a.setting(i));
                s.line((x, 537.), (x + 24. * dx, 537. + 24. * dy), 8., GOLD);
                if i == a.index() {
                    flag(s, x, 482., v.t)
                }
            }
        }
    }
    frame(s);
}
