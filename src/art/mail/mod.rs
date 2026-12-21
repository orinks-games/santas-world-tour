//! Paper toys for the second letter. The table, card, desk and journal
//! share the same drawing. Only the game can decide a story's outcome.
mod pacific;
mod winter;
use super::{
    bulbs,
    cards::{self, note, oval},
    district::peak,
    frame, ocean, sky, skyline, star, City, Color, Run, Scene, CRIMSON, GOLD, INK, IVORY, RED,
    TEAL,
};
use crate::season::{Bench, Guide, Job, Stamp};
use std::f32::consts::TAU;
const WOOD: Color = [111, 48, 58];
const HONEY: Color = [225, 131, 65];
const PAPER: Color = [255, 220, 162];
const FIR: Color = [19, 100, 88];
const NIGHT: Color = [38, 42, 81];

pub fn letter(s: &mut Scene, city: City, guide: Guide) {
    draw(s, city, Job::new(city).bench, None, None, guide);
}

pub fn desk(s: &mut Scene, r: &Run) {
    draw(
        s,
        r.at,
        r.round.job.as_ref().unwrap().bench,
        Some(r.cursor),
        None,
        r.round.guide(),
    );
}

pub fn card(s: &mut Scene, stamp: Stamp) {
    use Stamp::*;
    let city = stamp.city();
    let guide = match stamp {
        Pony => Guide::Pony,
        Fantail => Guide::Fantail,
        Roll(g) | Ship(g) => g,
        _ => Guide::Bell,
    };
    draw(s, city, Job::new(city).bench, None, Some(stamp), guide);
}

fn draw(
    s: &mut Scene,
    city: City,
    bench: Bench,
    focus: Option<usize>,
    stamp: Option<Stamp>,
    guide: Guide,
) {
    use Bench::*;
    sky(s, 0., city, None);
    skyline(s, city);
    if matches!(
        city,
        City::Sydney
            | City::Vancouver
            | City::Honolulu
            | City::Manila
            | City::Istanbul
            | City::Auckland
    ) {
        ocean(s, 0.);
    } else {
        s.rect(0., 304., 1000., 296., NIGHT);
        for i in 0..26 {
            let x = 22. + (193 * i % 807) as f32;
            let y = 318. + i as f32 * 7.;
            s.line((x, y), (x + 144., y), 3., [62, 63, 103]);
        }
    }
    let finished = stamp.is_some();
    bulbs(s, (0., 16.), (500., 28.), 42., 1.3);
    bulbs(s, (500., 28.), (1000., 16.), 42., 1.3);
    s.rect(0., 489., 1000., 111., WOOD);
    for i in 0..8 {
        s.rect(0., 500. + i as f32 * 13., 1000., 2., [150, 64, 55]);
    }
    s.rect(0., 488., 1000., 9., HONEY);
    s.rect(0., 493., 1000., 3., GOLD);
    let i = focus.unwrap_or(0);
    match bench {
        Southern { city, step } => super::southern::prop(s, city, usize::from(step), finished),
        Cart { fitted } => pacific::cart(s, i, fitted, stamp),
        Duet { lead } => pacific::duet(s, i, lead, stamp),
        Counter { sent, parcel } => pacific::counter(s, i, sent, parcel, finished),
        Railway { cars } => pacific::rail(s, i, cars, finished),
        Lantern { sheet } => pacific::lantern(s, i, sheet, stamp),
        Landing { door } => winter::courtyard(s, i, door, finished),
        Drums { beats } => winter::press(s, i, beats, guide, finished),
        Comic { drawn } => winter::comic(s, i, drawn, stamp),
        Lift { floor, loaded } => winter::theatre(s, i, floor, loaded, finished),
        Sled { left } => winter::sled(s, i, left, stamp),
        Book { room } => winter::book(s, i, room, stamp),
        Fleet { boat } => pacific::fleet(s, i, boat, guide, finished),
        Mixer { voice, ready } => pacific::studio(s, i, voice, ready, stamp),
    }
    if focus.is_none() && !finished {
        cards::envelope(s)
    }
    if finished {
        for x in [65., 935.] {
            star(s, x, 220., 16.);
            star(s, x + 26., 176., 6.);
            star(s, x - 28., 242., 8.);
        }
    }
    frame(s);
}

// A letter small enough to tuck into a toy, distinct from the full-size
// envelope used for selecting a story.
fn mail(s: &mut Scene, x: f32, y: f32, k: f32) {
    s.rect(x - 54. * k, y - 33. * k, 108. * k, 69. * k, INK);
    s.rect(x - 51. * k, y - 30. * k, 102. * k, 63. * k, IVORY);
    for d in [-1., 1.] {
        s.line(
            (x + d * 48. * k, y - 27. * k),
            (x, y + 7. * k),
            4. * k,
            WOOD,
        );
    }
    s.circle(x, y + 8. * k, 9. * k, RED);
}

fn disc(s: &mut Scene, x: f32, y: f32, r: f32, c: Color) {
    s.circle(x, y, r + 6., INK);
    s.circle(x, y, r, c);
}

fn wheel(s: &mut Scene, x: f32, y: f32, r: f32) {
    disc(s, x, y, r, HONEY);
    s.circle(x, y, r * 0.83, WOOD);
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        s.line(
            (x, y),
            (x + r * 0.84 * a.cos(), y + r * 0.84 * a.sin()),
            r * 0.12,
            GOLD,
        );
    }
    s.circle(x, y, r * 0.29, INK);
    s.circle(x, y, r * 0.18, IVORY);
}

fn taps(s: &mut Scene, x: f32, y: f32, n: u8, c: Color) {
    if n == 0 {
        s.line((x - 9., y), (x + 9., y), 4., c)
    }
    for j in 0..n {
        s.circle(x + ((2 * j + 1) as f32 - n as f32) * 13., y, 8., c)
    }
}

fn mark(s: &mut Scene, x: f32, y: f32, guide: Guide) {
    disc(s, x, y, 44., CRIMSON);
    s.circle(x, y, 39., RED);
    match guide {
        Guide::Bell => {
            s.circle(x, y + 19., 8., IVORY);
            s.circle(x, y - 5., 18., GOLD);
            s.rect(x - 18., y - 5., 36., 20., GOLD);
            s.rect(x - 24., y + 9., 48., 7., IVORY);
        }
        Guide::Pony => {
            s.circle(x, y, 25., GOLD);
            s.circle(x, y, 15., RED);
            s.rect(x - 18., y - 26., 36., 21., RED);
            for d in [-1., 1.] {
                s.rect(x + 20. * d - 7., y - 19., 14., 9., IVORY);
                s.circle(x + 16. * d, y + 12., 3., WOOD);
            }
        }
        Guide::Fantail => {
            s.line((x - 22., y + 24.), (x + 21., y - 23.), 5., IVORY);
            for j in 0..5 {
                let t = j as f32 * 6.;
                s.line(
                    (x - 11. + t, y + 12. - t),
                    (x - 12. + t, y - 3. - t),
                    6.,
                    PAPER,
                );
                s.line(
                    (x - 11. + t, y + 12. - t),
                    (x + 5. + t, y + 11. - t),
                    6.,
                    GOLD,
                );
            }
        }
    }
}

fn bow(s: &mut Scene, x: f32, y: f32) {
    for d in [-1., 1.] {
        s.line((x, y), (x + d * 24., y + 31.), 10., CRIMSON);
        s.circle(x + d * 16., y - 6., 16., RED);
        s.circle(x + d * 16., y - 6., 8., WOOD);
    }
    s.circle(x, y, 11., GOLD);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stamp_has_its_own_picture_even_on_the_same_card() {
        use Stamp::*;
        let mut pictures = vec![];
        for mark in [
            Pony,
            Fantail,
            Hum,
            Strum,
            Parcels,
            Train,
            Sail,
            Fish,
            Door,
            Roll(Guide::Bell),
            Roll(Guide::Pony),
            Roll(Guide::Fantail),
            Forest,
            Ballet,
            Puppet,
            Tin,
            Globe,
            Kitchen,
            Attic,
            Ship(Guide::Bell),
            Ship(Guide::Pony),
            Ship(Guide::Fantail),
            Breakfast,
            Chorus,
        ] {
            let mut page = Scene::from_lines(Vec::new());
            card(&mut page, mark);
            assert!(!pictures.contains(&page.shapes), "{mark:?}");
            pictures.push(page.shapes);
        }
    }
}
