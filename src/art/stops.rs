//! Illustrated optional stops. Every change of prop is accompanied by words in
//! the reading panel. The player can stay here for as long as they like.
use super::{
    blend, bulbs,
    cards::{note, oval, radio},
    district::{palm, peak},
    frame, hills, ocean, star, Color, Run, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use crate::crossing::{Activity, Echo, Site, Tone};
use std::f32::consts::TAU;
const TIMBER: Color = [103, 50, 59];
const OCHRE: Color = [217, 132, 65];
const FIR: Color = [22, 97, 92];
const NIGHT: Color = [37, 38, 83];

fn lantern(s: &mut Scene, x: f32, y: f32, k: f32, lit: bool) {
    for (w, h, c) in [
        (19., 59., INK),
        (15., 53., OCHRE),
        (12., 48., if lit { IVORY } else { NIGHT }),
    ] {
        s.rect(x - w * k, y - h * 0.5 * k, w * 2. * k, h * k, c);
    }
    peak(s, x, y - 50. * k, 27. * k, 24. * k, INK);
    s.circle(x, y - 46. * k, 4. * k, GOLD);
    if lit {
        star(s, x, y, 8. * k);
    }
}
fn backdrop(s: &mut Scene, site: Site, day: bool) {
    let (top, low) = if day {
        ([45, 125, 168], [255, 217, 154])
    } else {
        match site {
            Site::Theatre => ([24, 34, 86], [33, 167, 166]),
            Site::Windows => ([16, 31, 65], [75, 171, 165]),
            Site::Studio => ([62, 37, 92], [245, 121, 111]),
            _ => ([22, 34, 78], [210, 128, 140]),
        }
    };
    for i in 0..64 {
        s.rect(
            0.,
            i as f32 * 5.,
            1000.,
            6.,
            blend(top, low, i as f32 / 64.),
        );
    }
    if !day {
        for i in 0..79 {
            let (x, y) = ((i * 131 % 994) as f32, (i * i * 21 % 276) as f32);
            if i % 9 == 0 {
                star(s, x, y, 6.)
            } else {
                s.circle(x, y, 1.6, IVORY);
            }
        }
    }
    for (radius, c) in [(62., blend(low, IVORY, 0.34)), (53., GOLD), (46., IVORY)] {
        s.circle(792., 117., radius, c);
    }
    if site == Site::Theatre {
        hills(s, 0.);
    } else {
        ocean(s, 0.);
    }
}

fn beacon(s: &mut Scene, x: f32, y: f32, k: f32) {
    for i in 0..8 {
        let w = (29. + i as f32 * 2.) * k;
        s.rect(
            x - w,
            y + (i as f32 * 21. - 168.) * k,
            w * 2.,
            22. * k,
            if i / 2 % 2 == 0 { IVORY } else { CRIMSON },
        );
    }
    s.rect(x - 48. * k, y - 181. * k, 96. * k, 17. * k, INK);
    s.rect(x - 14. * k, y - 39. * k, 28. * k, 40. * k, INK);
    lantern(s, x, y - 210. * k, k * 1.32, true);
}

fn lagoon(s: &mut Scene, call: Option<Tone>, cursor: usize) {
    for (x, h) in [(45., 97.), (195., 148.), (341., 80.)] {
        peak(s, x, 309. - h, 176., h, [42, 74, 99]);
    }
    beacon(s, 257., 316., 0.89);
    // Bow, rails, cabin and three portholes on the launch.
    s.line((441., 436.), (921., 436.), 6., TEAL);
    for j in 0..18 {
        let p = j as f32;
        s.rect(
            469. + p * 3.,
            363. + 4. * p,
            415. - 7. * p,
            5.,
            if j < 3 { RED } else { INK },
        );
    }
    for x in [574., 672., 770.] {
        s.circle(x, 401., 14., TEAL);
        s.circle(x, 401., 9., GOLD);
    }
    s.rect(530., 281., 277., 84., IVORY);
    s.rect(509., 271., 312., 15., CRIMSON);
    for j in 0..5 {
        s.rect(545. + 51. * j as f32, 298., 37., 48., [40, 76, 99]);
    }
    s.line((620., 269.), (620., 150.), 7., INK);
    s.rect(621., 156., 86., 40., RED);
    star(s, 645., 176., 10.);
    bulbs(s, (502., 266.), (872., 341.), 25., 0.94);
    if let Some(sound) = call {
        let n = if sound == Tone::Knock { 2 } else { 1 };
        for i in 0..n {
            note(s, 735. + i as f32 * 54., 242. - i as f32 * 16., IVORY);
        }
    }
    for j in 0..12 {
        s.rect(
            9.,
            463. + j as f32 * 12.,
            493. + j as f32 * 38.,
            10.,
            if j % 2 == 0 { TIMBER } else { [135, 74, 65] },
        );
    }
    for x in [70., 288., 466.] {
        s.rect(x, 394., 30., 174., INK);
        s.rect(x - 5., 386., 40., 14., OCHRE);
        for d in [0., 13.] {
            s.rect(x - 4., 433. + d, 38., 7., IVORY);
        }
    }
    s.line((80., 417.), (482., 417.), 21., TIMBER);
    lantern(s, 85., 347., 1.54, cursor == 1 || call.is_some());
    if cursor == 0 {
        star(s, 306., 368., 13.);
    }
    bulbs(s, (90., 415.), (474., 415.), 48., 1.29);
}

fn theatre(s: &mut Scene, beak: bool, wings: bool, lit: bool, cursor: usize) {
    // Turquoise patterned facade around a back-lit paper screen.
    for side in [-1., 1.] {
        let x = 500. + side * 360.;
        s.circle(x, 223., 91., TEAL);
        s.rect(x - 83., 207., 166., 308., FIR);
        s.rect(x - 89., 228., 178., 12., GOLD);
        for j in 0..5 {
            let y = 264. + j as f32 * 53.;
            for k in 0..3 {
                star(
                    s,
                    x + (k as f32 - 1.) * 50.,
                    y,
                    if (j + k) % 2 == 0 { 18. } else { 9. },
                );
            }
        }
        s.line((x, 93.), (x, 143.), 5., GOLD);
        star(s, x, 93., 11.);
    }
    for (w, c) in [(281., INK), (269., TEAL), (250., GOLD), (241., FIR)] {
        s.rect(500. - w, 60., w * 2., 473., c);
    }
    for j in 0..14 {
        star(s, 252. + j as f32 * 38., 88., 9.);
    }
    s.circle(500., 296., 181., if lit { IVORY } else { [247, 204, 143] });
    s.rect(
        319.,
        296.,
        362.,
        174.,
        if lit { IVORY } else { [247, 204, 143] },
    );
    for i in 0..4 {
        let a = i as f32 * 13.;
        s.rect(
            271. + a,
            108.,
            14.,
            380.,
            if i % 2 == 0 { CRIMSON } else { RED },
        );
        s.rect(
            716. - a,
            108.,
            14.,
            380.,
            if i % 2 == 0 { RED } else { CRIMSON },
        );
    }
    let shade = if lit { INK } else { TIMBER };
    oval(s, 493., 344., 80., 39., shade);
    if beak {
        s.line((540., 308.), (566., 278.), 36., shade);
        s.circle(566., 277., 33., shade);
        s.line((591., 279.), (632., 283.), 13., shade);
        s.circle(577., 264., 5., GOLD);
    } else {
        s.line((538., 341.), (555., 253.), 35., shade);
        s.circle(563., 252., 30., shade);
        s.line((565., 249.), (605., 279.), 25., shade);
        for j in 0..4 {
            let y = 241. + j as f32 * 18.;
            s.line((547., y), (508., y + 23.), 13., shade);
        }
        s.line((556., 247.), (550., 201.), 11., shade);
        s.circle(573., 244., 5., IVORY);
    }
    if wings {
        for i in 0..6 {
            let f = i as f32;
            s.line((492., 339.), (441. - f * 9., 211. + f * 19.), 21., shade);
        }
        s.line((438., 350.), (383., 325.), 15., shade);
    } else {
        for (x, dx) in [(439., -30.), (468., 6.), (527., -12.), (542., 36.)] {
            s.line((x, 363.), (x + dx, 424.), 14., shade);
            s.line((x + dx, 424.), (x + dx + 18., 424.), 9., shade);
        }
        s.line((421., 334.), (391., 381.), 20., shade);
    }
    if lit {
        star(s, 489., 173., 17.);
    }
    s.rect(0., 490., 1000., 110., TIMBER);
    s.rect(0., 490., 1000., 11., GOLD);
    for j in 0..3 {
        lantern(s, 354. + j as f32 * 146., 534., 0.85, j == cursor || lit);
    }
}

fn windows(s: &mut Scene, seen: u8, choice: Option<Tone>, cursor: usize) {
    for i in 0..9 {
        let x = i as f32 * 125.;
        let h = 45. + (i * 53 % 128) as f32;
        peak(s, x, 312. - h, 180., h, NIGHT);
        peak(s, x, 312. - h, 43., h * 0.34, IVORY);
    }
    for (index, x) in [270., 730.].into_iter().enumerate() {
        let open = match choice {
            Some(Hearth) => index == 0,
            Some(_) => index == 1,
            None => seen & (1 << index) != 0,
        };
        s.rect(
            x - 183.,
            233.,
            366.,
            284.,
            if index == 0 { CRIMSON } else { FIR },
        );
        peak(s, x, 67., 218., 182., IVORY);
        peak(s, x, 98., 205., 162., INK);
        peak(s, x, 123., 178., 148., if index == 0 { RED } else { TEAL });
        s.rect(x - 133., 268., 266., 198., INK);
        s.rect(
            x - 122.,
            278.,
            244.,
            178.,
            if open { [254, 189, 97] } else { NIGHT },
        );
        star(s, x, 202., 29.);
        if index == 0 {
            oval(s, x, 370., 82., 53., IVORY);
            s.rect(
                x - 85.,
                315.,
                170.,
                55.,
                if open { [254, 189, 97] } else { NIGHT },
            );
            oval(s, x, 365., 85., 19., if open { INK } else { TIMBER });
            oval(s, x, 365., 73., 12., GOLD);
            s.line((x + 36., 368.), (x + 81., 306.), 12., TIMBER);
            s.rect(x - 38., 408., 76., 15., IVORY);
        } else {
            s.line((x, 389.), (x, 297.), 7., TIMBER);
            peak(s, x - 37., 309., 34., 70., IVORY);
            for j in 0..11 {
                let t = j as f32;
                s.rect(x - 93. + 3. * t, 386. + 3. * t, 186. - 6. * t, 4., CRIMSON);
            }
        }
        if open {
            bulbs(s, (x - 120., 275.), (x + 120., 275.), 26., 0.93);
        }
        lantern(
            s,
            x,
            490.,
            1.05,
            choice.is_some() && open || choice.is_none() && index == cursor,
        );
    }
    for j in 0..94 {
        let x = (j * 199 % 993) as f32;
        let y = (j * 37 % 581) as f32;
        s.circle(x, y, if j % 3 == 0 { 4. } else { 2. }, IVORY);
    }
}
fn station(s: &mut Scene, channel: usize, lead: Option<Tone>) {
    peak(s, 264., 211., 341., 191., NIGHT);
    for d in [-1., 1.] {
        s.rect(235. + d * 62., 101., 46., 141., INK);
    }
    s.rect(178., 136., 154., 101., INK);
    for j in 0..4 {
        s.rect(193. + j as f32 * 39., 161., 15., 29., GOLD);
    }
    s.line((255., 46.), (255., 140.), 6., INK);
    s.rect(255., 46., 57., 28., RED);
    s.rect(275., 46., 16., 28., IVORY);
    for d in [-1., 1.] {
        for k in 0..3 {
            let radius = (35. + k as f32 * 26.) * d;
            for j in -4..4 {
                let xy = |p: f32| {
                    (
                        511. + radius * (p * 0.19).cos(),
                        209. + radius * (p * 0.19).sin(),
                    )
                };
                s.line(
                    xy(j as f32),
                    xy(j as f32 + 1.),
                    6.,
                    if channel == 2 { TEAL } else { GOLD },
                );
            }
        }
    }
    s.circle(511., 209., 15., RED);
    s.rect(0., 479., 1000., 121., TIMBER);
    radio(s, 500., 401., 1 + channel);
    for (x, tone) in [(166., Rails), (831., Fiddle)] {
        s.circle(x, 388., 76., INK);
        s.circle(x, 388., 65., if lead == Some(tone) { GOLD } else { FIR });
        if tone == Fiddle {
            note(s, x - 20., 406., IVORY);
            note(s, x + 11., 412., IVORY);
        } else {
            for k in 0..5 {
                s.rect(x - 36., 352. + 16. * k as f32, 72., 7., IVORY);
            }
            for side in [-1., 1.] {
                s.rect(x + side * 24. - 4., 345., 8., 85., INK);
            }
        }
    }
    for j in 0..3 {
        let x = 390. + 110. * j as f32;
        s.rect(x - 43., 512., 86., 40., INK);
        let y = if channel == j { 519. } else { 505. };
        s.rect(x - 38., y, 76., 36., if channel == j { RED } else { IVORY });
    }
}

/// A pictogram on each recorded key follows the actual sample on tape.
fn key_art(s: &mut Scene, x: f32, y: f32, tone: Tone) {
    match tone {
        Knock => {
            for d in [-15., 15.] {
                s.circle(x + d, y, 10., GOLD);
                s.circle(x + d, y, 4., TIMBER);
            }
        }
        Whistle => {
            s.circle(x - 15., y, 10., GOLD);
            s.line((x - 15., y), (x + 25., y), 6., GOLD);
        }
        Horse => {
            for d in [-11., 11.] {
                s.line((x + d, y - 14.), (x + 1.35 * d, y + 8.), 7., GOLD);
                s.line(
                    (x + 1.35 * d, y + 10.),
                    (x + 1.35 * d + 9., y + 10.),
                    7.,
                    IVORY,
                );
            }
        }
        Bird => {
            for d in [-1., 1.] {
                s.line((x, y + 10.), (x + 16. * d, y - 8.), 6., TEAL);
                s.line((x + 16. * d, y - 8.), (x + 29. * d, y - 4.), 6., IVORY);
            }
        }
        Hearth => {
            s.line((x, y + 3.), (x + 18., y - 17.), 6., IVORY);
            for i in 0..12 {
                let d = i as f32;
                s.rect(x - 24. + d, y + d, 48. - 2. * d, 2., GOLD);
            }
        }
        Harbour => {
            s.line((x - 14., y + 17.), (x + 6., y - 8.), 6., OCHRE);
            s.line((x - 8., y - 17.), (x + 17., y + 1.), 12., IVORY);
        }
        Rails => {
            for d in [-16., 0., 16.] {
                s.rect(x + d - 3., y - 18., 6., 36., OCHRE);
            }
            for d in [-9., 9.] {
                s.rect(x - 29., y + d, 58., 4., IVORY);
            }
        }
        Fiddle => {
            for d in [-14., 14.] {
                s.line((x + d + 5., y + 8.), (x + d + 5., y - 14.), 5., IVORY);
                s.circle(x + d, y + 10., 8., GOLD);
            }
            s.line((x - 9., y - 14.), (x + 19., y - 14.), 6., IVORY);
        }
        Bell | Tone::MessBell => {
            s.circle(x, y + 13., 5., GOLD);
            s.circle(x, y - 3., 14., GOLD);
            s.rect(x - 20., y + 4., 40., 5., IVORY);
        }
        Tone::Parka => {
            for i in 0..5 {
                s.rect(x - 14., y - 18. + i as f32 * 8., 26., 4., IVORY);
            }
            s.rect(x - 4., y + 6., 17., 15., GOLD);
        }
        Water => {
            for i in -2..=2 {
                let x = x + i as f32 * 10.;
                s.line((x - 5., y), (x, y - 7.), 5., TEAL);
                s.line((x, y - 7.), (x + 5., y), 5., TEAL);
            }
            s.rect(x - 25., y + 8., 50., 4., IVORY);
        }
    }
}

fn studio(s: &mut Scene, notes: &[Tone], cursor: usize, samples: &[Tone]) {
    palm(s, 145., 128.);
    palm(s, 886., 179.);
    peak(s, 306., 208., 224., 106., [27, 76, 96]);
    s.rect(0., 438., 1000., 162., TIMBER);
    s.rect(166., 169., 668., 358., INK);
    s.rect(176., 181., 648., 332., OCHRE);
    s.rect(203., 202., 594., 211., NIGHT);
    for x in [346., 654.] {
        s.circle(x, 303., 90., TEAL);
        s.circle(x, 303., 79., IVORY);
        s.circle(x, 303., 67., TIMBER);
        for j in 0..5 {
            let a = TAU * (j as f32 / 5. + notes.len() as f32 / 18.);
            s.circle(x + 44. * a.cos(), 303. + 44. * a.sin(), 17., IVORY);
        }
        s.circle(x, 303., 15., INK);
        s.circle(x, 303., 7., GOLD);
    }
    s.line((346., 385.), (654., 385.), 7., CRIMSON);
    for i in 0..3 {
        let x = 362. + i as f32 * 138.;
        s.rect(x - 56., 432., 112., 60., INK);
        if let Some(tone) = notes.get(i) {
            key_art(s, x, 462., *tone);
        } else {
            s.rect(x - 25., 460., 50., 4., TEAL);
        }
    }
    let keys = if notes.len() == 3 {
        3
    } else {
        samples.len() + usize::from(!notes.is_empty())
    };
    for i in 0..keys {
        let x = 500. + (i as f32 - (keys - 1) as f32 * 0.5) * 116.;
        let y = if i == cursor { 544. } else { 536. };
        s.rect(x - 49., y, 98., 27., if i == cursor { RED } else { IVORY });
        if i == cursor {
            s.circle(x, y + 13., 7., INK);
        }
    }
}

use Tone::*;
pub fn picture(
    s: &mut Scene,
    site: Site,
    state: Option<&Activity>,
    result: Option<Echo>,
    cursor: usize,
    r: &Run,
) {
    let received = if let Some(Echo::Sound(t)) = result {
        Some(t)
    } else {
        None
    };
    if site != Site::Polar {
        backdrop(s, site, site.daylit(r.time()));
    }
    match site {
        Site::Lagoon => {
            let call = if let Some(Activity::Jetty { answer, .. }) = state {
                *answer
            } else {
                received
            };
            lagoon(s, call, cursor);
        }
        Site::Theatre => {
            let (head, body) = if let Some(Activity::Screen { beak, wings, .. }) = state {
                (*beak, *wings)
            } else {
                (received == Some(Bird), received == Some(Bird))
            };
            theatre(s, head, body, result.is_some(), cursor);
        }
        Site::Windows => {
            let seen = if let Some(Activity::Windows { seen }) = state {
                *seen
            } else {
                3
            };
            windows(s, seen, received, cursor);
        }
        Site::Station => {
            let lead = if let Some(Activity::Dial { lead, .. }) = state {
                *lead
            } else {
                received
            };
            station(s, cursor, lead);
        }
        Site::Polar => super::southern::polar(s, state, received, cursor),
        Site::Studio => {
            let notes: &[Tone] = match (state, &result) {
                (Some(Activity::Tape { notes }), _) => notes,
                (_, Some(Echo::Song(notes))) => notes,
                _ => &[],
            };
            studio(s, notes, cursor, &r.samples());
        }
    }
    bulbs(s, (14., 23.), (985., 23.), 42., 1.23);
    if result.is_some() {
        s.circle(904., 501., 52., CRIMSON);
        s.circle(904., 501., 45., GOLD);
        s.circle(904., 501., 39., CRIMSON);
        note(s, 895., 520., IVORY);
    }
    frame(s);
}

fn token(s: &mut Scene, site: Site, x: f32, y: f32) {
    match site {
        Site::Lagoon => beacon(s, x, y + 34., 0.28),
        Site::Theatre => {
            s.circle(x, y - 9., 24., TEAL);
            s.rect(x - 29., y - 3., 58., 31., GOLD);
            s.circle(x, y + 13., 10., INK);
            s.rect(x - 10., y + 12., 20., 17., INK);
            star(s, x, y - 39., 6.);
        }
        Site::Windows => {
            s.rect(x - 26., y, 52., 33., RED);
            peak(s, x, y - 30., 37., 36., IVORY);
            s.rect(x - 11., y + 8., 22., 17., GOLD);
        }
        Site::Station => {
            for d in [-1., 1.] {
                s.line((x + d * 21., y + 26.), (x, y - 28.), 6., IVORY);
            }
            s.line((x - 14., y + 7.), (x + 14., y + 7.), 6., GOLD);
            s.circle(x, y - 24., 11., RED);
        }
        Site::Polar => {
            s.rect(x - 30., y - 18., 60., 42., RED);
            peak(s, x, y - 49., 39., 33., IVORY);
            star(s, x, y, 8.);
        }
        Site::Studio => {
            s.rect(x - 37., y - 23., 74., 46., CRIMSON);
            for d in [-1., 1.] {
                s.circle(x + d * 15., y, 12., IVORY);
                s.circle(x + d * 15., y, 6., INK);
            }
        }
    }
}

/// A little route card strapped beside the handlebar. The pin follows the
/// fraction of the journey at which the stop actually occurs.
pub fn itinerary(s: &mut Scene, r: &Run, site: Site) {
    let chose = r.cursor == 1;
    let (a, b) = site.legs(r.at, r.target);
    let x = 94. + 213. * (a as f32 / (a + b) as f32);
    s.rect(39., 339., 325., 217., INK);
    s.rect(46., 346., 311., 203., GOLD);
    s.rect(51., 351., 301., 193., [27, 70, 91]);
    for j in 0..7 {
        let y = 361. + 27. * j as f32;
        s.rect(55., y, 293., 1., [57, 101, 117]);
    }
    for j in 0..10 {
        s.rect(60. + 31. * j as f32, 354., 1., 185., [57, 101, 117]);
    }
    let line = if chose { GOLD } else { [112, 146, 158] };
    s.line(
        (94., 495.),
        (307., 495.),
        if chose { 3. } else { 7. },
        if chose { INK } else { GOLD },
    );
    s.line((94., 495.), (x, 406.), 5., line);
    s.line((x, 406.), (307., 495.), 5., line);
    s.circle(x, 406., 45., line);
    s.circle(x, 406., 41., NIGHT);
    token(s, site, x, 406.);
    for end in [94., 307.] {
        s.circle(end, 495., 14., CRIMSON);
        s.circle(end, 495., 7., IVORY);
    }
    star(
        s,
        if chose { (94. + x) / 2. } else { 191. },
        if chose { 451. } else { 495. },
        13.,
    );
}

pub fn flyby(s: &mut Scene, r: &Run, f: f32, reduced: bool) {
    let Some(site) = r.chart.via else { return };
    let distance = r.site_fraction() as f32 - f;
    if !reduced && !(-0.12..=0.32).contains(&distance) {
        return;
    }
    let phase = if reduced { 0. } else { 1. - distance / 0.32 };
    let x = 225. - phase * 77.;
    let y = 365. + phase * 98.;
    oval(s, x, y + 29., 75., 23., INK);
    oval(s, x, y + 21., 69., 21., FIR);
    token(s, site, x, y);
    for d in [-1., 1.] {
        star(s, x + d * 50., y + 16., 6.);
    }
}
