//! Objects in the letters and their finished counterparts in the album.
//! The same progress used for speech drives lights, notes and food layers.
use super::{
    bulbs, district::peak, ferry, ocean, sky, skyline, star, City, Color, Page, Run, Scene,
    CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use std::f32::consts::TAU;

const WOOD: Color = [142, 67, 61];
const PASTRY: Color = [247, 160, 77];
const CREAM: Color = [255, 221, 165];
const FIR: Color = [21, 96, 89];

pub(super) fn oval(s: &mut Scene, x: f32, y: f32, w: f32, h: f32, c: Color) {
    for j in 0..32 {
        let u = j as f32 / 16. - 0.97;
        let r = (1. - u * u).sqrt() * w;
        s.rect(x - r, y + h * u, r * 2., h / 16. + 1., c);
    }
}

pub(super) fn note(s: &mut Scene, x: f32, y: f32, c: Color) {
    s.line((x + 9., y), (x + 9., y - 42.), 6., c);
    s.line((x + 9., y - 42.), (x + 26., y - 33.), 6., c);
    s.circle(x, y, 11., c);
}

pub(super) fn envelope(s: &mut Scene) {
    s.rect(42., 425., 188., 124., INK);
    s.rect(40., 416., 188., 124., IVORY);
    for x in [41., 227.] {
        s.line((x, 537.), (134., 464.), 3., PASTRY);
        s.line((x, 419.), (134., 486.), 5., WOOD);
    }
    s.circle(134., 486., 19., CRIMSON);
    star(s, 134., 486., 9.);
}

pub(super) fn parol(s: &mut Scene, x: f32, y: f32, lit: bool) {
    let col = if lit { GOLD } else { [60, 66, 106] };
    s.line((x, 286.), (x, y), 4., INK);
    for d in [-1., 1.] {
        for j in -1..=1 {
            s.line(
                (x + d * 40., y + 45.),
                (x + d * 46. + j as f32 * 9., y + 117.),
                6.,
                if lit { RED } else { INK },
            );
        }
    }
    s.circle(x, y, 80., INK);
    s.circle(x, y, 73., if lit { RED } else { FIR });
    s.circle(x, y, 63., if lit { CRIMSON } else { INK });
    let tip = |j: usize| {
        let a = j as f32 * TAU / 5.;
        (x + 77. * a.sin(), y - 77. * a.cos())
    };
    for i in 0..5 {
        s.line(tip(i), tip(i + 2), 12., col);
    }
    s.circle(x, y, 31., col);
    star(s, x, y, 19.);
}

fn cake(s: &mut Scene, x: f32, y: f32, layers: usize, strawberries: bool) {
    oval(s, x, y + 4., 184., 35., INK);
    oval(s, x, y - 6., 180., 32., TEAL);
    oval(s, x, y - 10., 157., 23., IVORY);
    if layers == 0 {
        return;
    }
    s.rect(x - 135., y - 69., 270., 59., PASTRY);
    oval(s, x, y - 10., 135., 22., PASTRY);
    oval(s, x, y - 23., 135., 21., CREAM);
    s.rect(x - 135., y - 65., 270., 42., CREAM);
    oval(s, x, y - 65., 136., 24., IVORY);
    if layers == 1 {
        return;
    }
    for i in 0..9 {
        let u = i as f32 - 4.;
        let dx = x + u * 30.;
        let dy = y - 64. - u * u * 0.92;
        s.circle(dx, dy, 22., IVORY);
        s.circle(dx, dy - 17., 12., IVORY);
    }
    if layers < 3 {
        return;
    }
    for dx in [-78., 0., 78.] {
        let x = x + dx;
        let y = y - 103. - dx.abs() * 0.1;
        s.circle(x, y, 23., if strawberries { RED } else { CRIMSON });
        if strawberries {
            s.circle(x - 6., y - 4., 4., IVORY);
            for d in [-1., 1.] {
                s.line((x, y - 18.), (x + d * 16., y - 28.), 9., FIR);
            }
        } else {
            s.circle(x, y, 18., GOLD);
            for i in 0..7 {
                let a = i as f32 * TAU / 7.;
                s.circle(x + a.cos() * 11., y + a.sin() * 11., 2.5, INK);
            }
        }
    }
}

pub(super) fn carriage(s: &mut Scene, x: f32, y: f32, bus: bool) {
    for dx in [40., 230.] {
        s.circle(x + dx, y + 10., 26., INK);
        s.circle(x + dx, y + 10., 13., GOLD);
    }
    s.rect(x, y - 101., 270., 116., CRIMSON);
    s.rect(x - 5., y - 108., 280., 14., RED);
    s.rect(x, y - 22., 270., 10., GOLD);
    for i in 0..6 {
        let x = x + 12. + 42. * i as f32;
        s.rect(x, y - 80., 34., 45., IVORY);
        s.circle(x + 17., y - 52., 9., INK);
        s.rect(x + 7., y - 44., 20., 9., INK);
    }
    if bus {
        s.rect(x, y - 158., 270., 60., RED);
        for i in 0..7 {
            s.rect(x + 10. + 36. * i as f32, y - 148., 30., 36., INK);
        }
        s.rect(x + 128., y - 158., 4., 60., GOLD);
    } else {
        s.line((x + 135., y - 108.), (x + 135., y - 142.), 8., INK);
        s.circle(x + 135., y - 144., 12., GOLD);
    }
}

pub(super) fn radio(s: &mut Scene, x: f32, y: f32, channel: usize) {
    s.line((x + 104., y - 78.), (x + 189., y - 187.), 6., IVORY);
    s.circle(x + 189., y - 187., 10., RED);
    s.rect(x - 171., y - 81., 342., 165., INK);
    s.rect(x - 161., y - 72., 322., 146., WOOD);
    s.rect(x - 144., y - 58., 121., 115., INK);
    for i in 0..10 {
        s.rect(x - 133., y - 48. + i as f32 * 10., 99., 4., PASTRY);
    }
    s.rect(x - 3., y - 58., 146., 51., FIR);
    for i in 0..5 {
        let x = x + 12. + i as f32 * 29.;
        s.rect(x, y - 50., 3., 13., IVORY);
        s.circle(x, y - 23., 7., if channel == i { GOLD } else { TEAL });
    }
    for d in [22., 118.] {
        s.circle(x + d, y + 32., 26., INK);
        s.circle(x + d, y + 30., 20., GOLD);
        s.line((x + d, y + 30.), (x + d - 9., y + 16.), 5., WOOD);
    }
}

pub(super) fn horse(s: &mut Scene, x: f32, y: f32, body: Color) {
    for d in [-1., 1.] {
        s.line((x + d * 22., y + 7.), (x + d * 44., y + 36.), 12., body);
        s.line((x + d * 44., y + 36.), (x + d * 51., y + 32.), 8., INK);
    }
    s.line((x - 38., y), (x - 63., y + 15.), 15., WOOD);
    oval(s, x, y, 46., 23., body);
    s.line((x + 31., y), (x + 44., y - 44.), 23., body);
    s.circle(x + 48., y - 40., 18., body);
    s.line((x + 44., y - 42.), (x + 68., y - 34.), 15., body);
    s.line((x + 40., y - 48.), (x + 39., y - 63.), 7., body);
    s.circle(x + 54., y - 42., 4., INK);
    s.rect(x - 16., y - 22., 36., 24., RED);
    s.rect(x - 16., y - 6., 36., 7., GOLD);
}

// 'None' is a finished postcard. In a delivery, a change in the puzzle
// updates its object without revealing the solution in advance.
pub(super) fn illustrate(s: &mut Scene, city: City, run: Option<&Run>) {
    use City::*;
    let card = run.is_none();
    let solved = run.is_none_or(|r| r.page == Page::Thanks);
    let step = if solved { 3 } else { run.unwrap().work.step };
    let lights = if solved {
        if matches!(city, Manila | Rio) {
            5
        } else {
            6
        }
    } else {
        run.unwrap().work.lights
    };
    let cursor = run.map_or(0, |r| r.cursor);
    sky(s, 0., city, None);
    skyline(s, city);
    if matches!(city, Sydney | Manila | Istanbul | Vancouver | Honolulu) {
        ocean(s, 0.);
        if matches!(city, Sydney | Istanbul) {
            ferry(s, 97.);
        }
    } else {
        s.rect(0., 303., 1000., 297., [46, 52, 91]);
        for i in 0..24 {
            let y = 322. + 11. * i as f32;
            let x = 20. + (i * 233 % 784) as f32;
            s.line((x, y), (x + 112., y), 3., [87, 90, 127]);
        }
    }
    if !card {
        s.rect(0., 490., 1000., 110., WOOD);
        s.rect(0., 490., 1000., 9., PASTRY);
        for j in 0..6 {
            s.rect(0., 506. + j as f32 * 14., 1000., 2., [112, 54, 60]);
        }
    }
    match city {
        Auckland => unreachable!("Auckland has a garden scene"),
        Wellington => {
            s.line((18., 395.), (970., 232.), 6., INK);
            carriage(s, 320., 471., false);
            s.rect(644., 336., 207., 180., IVORY);
            for i in 0..5 {
                s.rect(670., 390. + i as f32 * 14., 154., 3., WOOD);
            }
            for i in 0..4 {
                note(s, 684. + i as f32 * 37., 435. - (i % 3) as f32 * 14., INK);
            }
            if step > 0 {
                for x in [662., 833.] {
                    for y in [353., 497.] {
                        s.circle(x, y, 11., RED);
                    }
                }
            }
        }
        Sydney => cake(s, 648., 491., step, false),
        Tokyo => {
            for y in [475., 505.] {
                s.rect(47., y, 906., 7., TEAL);
            }
            carriage(s, 273., 455., false);
            let x = if step == 0 { 763. } else { 685. };
            s.rect(x - 161., 455., 322., 28., RED);
            for d in [-106., 106.] {
                s.circle(x + d, 488., 18., INK);
                s.circle(x + d, 488., 9., GOLD);
            }
            cake(s, x, 433., 3, true);
        }
        Manila => {
            for i in 0..3 {
                parol(s, 290. + i as f32 * 207., 406., lights & (1 << i) != 0);
            }
        }
        Istanbul => {
            s.rect(383., 477., 492., 31., GOLD);
            s.rect(393., 465., 472., 14., IVORY);
            for x in [474., 596.] {
                s.circle(x, 428., 37., IVORY);
                s.rect(x - 23., 365., 46., 63., IVORY);
                s.line((x - 30., 363.), (x + 30., 363.), 8., GOLD);
                s.circle(x, 428., 30., CRIMSON);
                s.rect(x - 16., 386., 32., 42., CRIMSON);
                s.line((x - 11., 346.), (x + 4., 311.), 4., IVORY);
            }
            for i in 0..4 {
                let x = 737. + (i % 2) as f32 * 46.;
                let y = 436. - (i / 2) as f32 * 47.;
                s.circle(x, y, 27., PASTRY);
                star(s, x, y, 13.);
            }
            if step >= 2 {
                s.rect(407., 489., 444., 22., TEAL);
            }
        }
        Vienna => {
            peak(s, 520., 237., 253., 88., RED);
            s.rect(260., 322., 520., 21., GOLD);
            for i in 0..3 {
                let x = 353. + 167. * i as f32;
                s.rect(x - 4., 340., 8., 155., PASTRY);
                let raised = [2, 0, 1][..step].contains(&i);
                horse(
                    s,
                    x,
                    if raised { 413. } else { 449. },
                    if i == 1 { CREAM } else { IVORY },
                );
                note(s, x, 301., if raised { IVORY } else { INK });
            }
            s.rect(260., 493., 520., 24., CRIMSON);
            s.rect(265., 493., 510., 6., GOLD);
        }
        London => {
            carriage(s, 262., 474., true);
            s.rect(616., 456., 227., 52., TEAL);
            s.rect(645., 456., 10., 52., GOLD);
            s.rect(804., 456., 10., 52., GOLD);
            for d in [-1., 1.] {
                for j in 0..30 {
                    let x = 730. + d * (120. + j as f32 * 1.4);
                    s.rect(x, 478. - j as f32, 3., 10. + 2. * j as f32, RED);
                }
            }
            for i in 0..5 {
                let x = 622. + i as f32 * 53.;
                peak(s, x, 327., 29., 79., GOLD);
                s.circle(x, 326., 8., IVORY);
            }
            s.rect(593., 404., 270., 26., GOLD);
            for i in 0..5 {
                s.circle(621. + i as f32 * 53., 415., 8., CRIMSON);
            }
        }
        NewYork => {
            s.rect(
                477.,
                469.,
                46.,
                62.,
                if lights & 1 != 0 { IVORY } else { WOOD },
            );
            peak(s, 500., 280., 110., 139., FIR);
            peak(s, 500., 341., 177., 139., FIR);
            for (i, (y, w)) in [(280., 110.), (341., 177.)].into_iter().enumerate() {
                for j in 0..10 {
                    let x = 500. + (j as f32 / 9. - 0.5) * w * 1.46;
                    s.circle(
                        x,
                        y + 96. + 13. * (j % 2) as f32,
                        10.,
                        if lights & (4 >> i) != 0 { GOLD } else { INK },
                    );
                }
            }
            star(s, 500., 269., 29.);
            for x in [309., 675.] {
                s.rect(x, 433., 66., 85., RED);
                s.rect(x + 25., 433., 14., 85., GOLD);
            }
        }
        Montreal => {
            s.rect(308., 458., 388., 59., if step >= 1 { WOOD } else { INK });
            for i in 0..8 {
                s.rect(320. + i as f32 * 47., 461., 33., 51., PASTRY);
            }
            if step >= 2 || run.is_some_and(|r| r.page == Page::Letter) {
                oval(s, 500., 436., 173., 44., INK);
                oval(s, 500., 411., 173., 53., PASTRY);
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.;
                    s.line(
                        (500. + 41. * a.cos(), 411. + 13. * a.sin()),
                        (500. + 118. * a.cos(), 411. + 36. * a.sin()),
                        7.,
                        WOOD,
                    );
                }
            }
            for i in 0..8 {
                for j in 0..4 {
                    s.rect(
                        if solved { 337. } else { 682. } + i as f32 * 30.,
                        441. + j as f32 * 22.,
                        30.,
                        22.,
                        [RED, CREAM, FIR][(i + j) % 3],
                    );
                }
            }
        }
        Vancouver => {
            for i in 0..3 {
                let x = 192. + 270. * i as f32;
                let y = 396. + i as f32 * 31.;
                s.line((x - 92., y), (x + 94., y), 29., CRIMSON);
                s.line((x, y - 134.), (x, y), 6., IVORY);
                bulbs(s, (x - 91., y - 11.), (x, y - 124.), 16., 0.99);
                bulbs(s, (x, y - 124.), (x + 92., y - 15.), 25., 0.99);
                s.circle(x + 92., y - 18., 10., TEAL);
            }
            if !card {
                radio(s, 561., 430., if step > 0 { 2 } else { cursor });
            }
        }
        Honolulu => {
            if card {
                bulbs(s, (60., 84.), (924., 48.), 132., 1.45);
                s.rect(0., 472., 1000., 117., CREAM);
                for x in [639., 746.] {
                    s.rect(x, 392., 64., 118., INK);
                    s.rect(x - 6., 387., 76., 23., IVORY);
                    s.circle(x + 64., 491., 32., INK);
                    s.rect(x, 481., 65., 42., INK);
                }
            }
            radio(s, if card { 336. } else { 500. }, 424., step);
            for i in 0..step {
                note(s, 612. + 52. * i as f32, 332. - i as f32 * 28., GOLD);
            }
        }
        Nairobi | CapeTown | Rio | BuenosAires => {
            super::southern::delivery(s, city, step, lights, solved)
        }
        Reykjavik => {
            let cover = if solved { CRIMSON } else { WOOD };
            s.rect(274., 342., 453., 183., cover);
            for x in [291., 504.] {
                s.rect(x, 327., 204., 176., CREAM);
                s.rect(x + 4., 321., 197., 172., IVORY);
                for i in 0..6 {
                    s.rect(
                        x + 20.,
                        369. + i as f32 * 19.,
                        147. - (i % 3) as f32 * 13.,
                        4.,
                        [137, 94, 105],
                    );
                }
            }
            if step >= 1 {
                s.rect(497., 321., 6., 182., WOOD);
            }
            if step >= 2 {
                for i in 0..8 {
                    s.rect(487., 343. + i as f32 * 19., 24., 7., TEAL);
                }
            }
            if solved {
                s.rect(642., 322., 25., 215., RED);
                star(s, 654., 508., 8.);
            }
        }
    }
    if run.is_some_and(|r| r.page == Page::Letter) {
        envelope(s);
    }
    if solved {
        for (x, y) in [(107., 388.), (863., 442.), (251., 367.), (802., 302.)] {
            star(s, x, y, 10.);
        }
    }
    if card {
        bulbs(s, (8., 34.), (991., 34.), 54., 1.13);
    }
}
