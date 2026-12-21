//! Southern city streets, delivery props and the players' optional errands.
mod polar;
mod santa;

pub(super) use polar::polar;
pub(super) use santa::santa;

use super::{
    blend, bulbs, district::palm, City, Color, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use crate::adventure::Card;
use City::*;

const DEEP: Color = [25, 43, 67];
const WOOD: Color = [102, 57, 62];
const TERRA: Color = [185, 94, 85];
const AMBER: Color = [241, 161, 102];
const CREAM: Color = [239, 202, 169];
const SLATE: Color = [54, 85, 102];

pub(super) fn fill(s: &mut Scene, points: &[(f32, f32)], color: Color) {
    let lo = points.iter().map(|p| p.1).fold(600., f32::min);
    let hi = points.iter().map(|p| p.1).fold(0., f32::max);
    let mut xs = Vec::with_capacity(points.len());
    let mut y = lo;
    while y < hi {
        let height = (hi - y).min(3.);
        let centre = y + height / 2.;
        xs.clear();
        for ((a, b), (c, d)) in points
            .iter()
            .copied()
            .zip(points.iter().copied().cycle().skip(1))
        {
            if (b <= centre && d > centre) || (d <= centre && b > centre) {
                xs.push(a + (c - a) * (centre - b) / (d - b));
            }
        }
        xs.sort_unstable_by(f32::total_cmp);
        for span in xs.chunks_exact(2) {
            s.rect(span[0], y, span[1] - span[0], height + 1.2, color);
        }
        y += height;
    }
}

fn window(s: &mut Scene, x: f32, y: f32, w: f32, h: f32, lit: bool) {
    s.rect(x - 3., y - 4., w + 6., h + 11., DEEP);
    let light = if lit { GOLD } else { [95, 146, 161] };
    s.rect(x, y, w, h, light);
    s.rect(x, y, w, h * 0.31, blend(light, IVORY, 0.45));
    s.rect(x + w * 0.48, y, 3., h, WOOD);
    s.rect(x, y + h * 0.47, w, 3., WOOD);
    s.rect(x - 5., y + h, w + 10., 5., CREAM);
}

fn flowers(s: &mut Scene, x: f32, y: f32, w: f32, petal: Color) {
    s.rect(x - 3., y + 8., w + 6., 11., WOOD);
    for i in 0..9 {
        let x = x + (i * 17 % 37) as f32 * w / 38.;
        let y = y + (i * 23 % 9) as f32 - 5.;
        s.line((x, y), (x + 3., y + 13.), 3., [45, 106, 79]);
        s.circle(x, y, 4., petal);
    }
}

fn facade(s: &mut Scene, x: f32, y: f32, w: f32, rows: u8, wall: Color) {
    let base = y + f32::from(rows) * 44. + 35.;
    s.rect(x, y, w, base - y, wall);
    s.rect(x + w - 10., y, 10., base - y, blend(wall, INK, 0.26));
    s.rect(x - 7., y, w + 14., 7., DEEP);
    s.rect(x + 3., y + 7., w - 5., 4., blend(wall, CREAM, 0.5));
    for row in 0..rows {
        let top = y + 20. + f32::from(row) * 44.;
        for col in 0..3 {
            let left = x + 13. + col as f32 * (w - 17.) / 3.;
            window(s, left, top, (w - 29.) / 4.2, 24., (row + col) % 3 != 1);
            if (row + col) % 3 == 2 {
                flowers(s, left, top + 16., (w - 30.) / 4.2, AMBER);
            }
        }
        s.rect(x, top + 35., w, 3., blend(wall, CREAM, 0.52));
    }
    s.rect(x + w * 0.43, base - 31., w * 0.16, 31., DEEP);
    s.circle(x + w * 0.56, base - 13., 2., GOLD);
}

pub(super) fn skyline(s: &mut Scene, city: City) {
    match city {
        Nairobi => {
            // Cylindrical tower, its sunshade rings and the roof amphitheatre.
            s.rect(508., 134., 99., 178., [175, 108, 88]);
            s.rect(518., 139., 13., 171., AMBER);
            s.rect(586., 141., 21., 171., [133, 75, 72]);
            for n in 0..18 {
                let y = 146. + n as f32 * 9.;
                s.rect(499., y, 117., 2., CREAM);
                s.rect(543., y + 3., 32., 3., SLATE);
            }
            s.rect(495., 126., 125., 9., WOOD);
            s.rect(508., 114., 99., 12., AMBER);
            s.rect(530., 95., 56., 19., TERRA);
            s.rect(555., 65., 5., 32., DEEP);
            for (x, y, c) in [
                (35., 204., [81, 117, 123]),
                (173., 175., TERRA),
                (744., 201., [86, 130, 126]),
                (878., 246., TERRA),
            ] {
                facade(s, x, y, 109., 2, c);
            }
            for (x, y) in [(94., 222.), (855., 250.)] {
                s.line((x - 12., 338.), (x, y), 8., WOOD);
                for i in 0..23 {
                    s.circle(
                        x - 63. + (i * 31 % 119) as f32,
                        y - (i * 17 % 48) as f32,
                        10. + (i % 3) as f32,
                        [[111, 90, 151], [158, 116, 168], [190, 146, 188]][i % 3],
                    );
                }
            }
        }
        CapeTown => {
            fill(
                s,
                &[
                    (0., 250.),
                    (67., 224.),
                    (145., 155.),
                    (235., 159.),
                    (319., 83.),
                    (445., 84.),
                    (509., 89.),
                    (633., 94.),
                    (697., 112.),
                    (774., 209.),
                    (857., 229.),
                    (1000., 286.),
                    (1000., 324.),
                    (0., 324.),
                ],
                [49, 75, 101],
            );
            fill(
                s,
                &[
                    (320., 84.),
                    (455., 86.),
                    (513., 92.),
                    (580., 99.),
                    (535., 149.),
                    (518., 202.),
                    (410., 254.),
                    (271., 314.),
                    (180., 321.),
                    (279., 170.),
                ],
                [82, 105, 123],
            );
            for i in 0..25 {
                let x = 285. + (i * 17) as f32;
                let y = 87. + (i * 7 % 26) as f32;
                s.circle(x, y, 10. + (i % 5) as f32, [208, 215, 212]);
            }
            for (n, c) in [
                [202, 129, 86],
                [96, 157, 140],
                [220, 152, 136],
                [113, 155, 187],
                [210, 125, 98],
                [241, 187, 108],
            ]
            .into_iter()
            .enumerate()
            {
                let x = 48. + 149. * n as f32;
                let y = 233. + (n * 11 % 22) as f32;
                facade(s, x, y, 127., 1, c);
                s.rect(x - 6., y - 8., 139., 9., CREAM);
                for j in 0..7 {
                    s.rect(x + (j * 17) as f32, y - 11., 11., 5., DEEP);
                }
            }
        }
        Rio => {
            fill(
                s,
                &[
                    (0., 302.),
                    (111., 248.),
                    (204., 155.),
                    (273., 140.),
                    (343., 184.),
                    (427., 275.),
                    (550., 276.),
                    (624., 246.),
                    (666., 124.),
                    (688., 95.),
                    (718., 89.),
                    (749., 103.),
                    (779., 152.),
                    (795., 215.),
                    (853., 255.),
                    (1000., 289.),
                    (1000., 323.),
                    (0., 323.),
                ],
                [38, 103, 101],
            );
            fill(
                s,
                &[
                    (709., 91.),
                    (747., 105.),
                    (778., 151.),
                    (806., 232.),
                    (862., 261.),
                    (786., 268.),
                    (749., 222.),
                    (704., 145.),
                ],
                [81, 143, 131],
            );
            for i in 0..8 {
                let x = 42. + i as f32 * 128.;
                let y = 224. + (i * 29 % 61) as f32;
                facade(
                    s,
                    x,
                    y,
                    89.,
                    2,
                    [[173, 104, 98], [98, 148, 140], [201, 149, 101]][i % 3],
                );
            }
            palm(s, 925., 176.);
            palm(s, 103., 176.);
        }
        BuenosAires => {
            fill(
                s,
                &[
                    (477., 121.),
                    (497., 94.),
                    (518., 121.),
                    (512., 317.),
                    (484., 317.),
                ],
                CREAM,
            );
            s.rect(498., 121., 20., 198., [186, 142, 135]);
            s.rect(497., 128., 5., 10., INK);
            s.rect(462., 307., 71., 10., AMBER);
            for (x, y, w) in [
                (12., 204., 130.),
                (163., 235., 154.),
                (618., 208., 143.),
                (795., 184., 168.),
            ] {
                facade(s, x, y, w, 2, [161, 111, 107]);
                s.rect(x - 11., y + 3., w + 22., 8., CREAM);
                for i in 0..7 {
                    s.rect(x + i as f32 * (w / 7.), y - 9., 7., 12., CREAM);
                }
            }
            for x in [330., 578.] {
                s.rect(x, 201., 4., 105., DEEP);
                s.rect(x + 4., 202., 35., 23., [173, 212, 224]);
                s.rect(x + 4., 210., 35., 7., IVORY);
                s.circle(x + 21., 213., 3., GOLD);
            }
        }
        _ => unreachable!("southern city silhouette"),
    }
}

fn bench(s: &mut Scene) {
    fill(
        s,
        &[(171., 376.), (820., 376.), (925., 491.), (75., 491.)],
        TERRA,
    );
    s.rect(75., 489., 850., 34., WOOD);
    s.rect(75., 489., 850., 6., AMBER);
    for n in 0..5 {
        let y = 396. + n as f32 * 18.;
        s.line(
            (188. - n as f32 * 22., y),
            (813. + n as f32 * 21., y),
            2.,
            [154, 74, 70],
        );
    }
}

fn cup(s: &mut Scene, x: f32, y: f32, tone: Color) {
    s.circle(x + 29., y - 20., 13., INK);
    s.circle(x + 29., y - 20., 8., WOOD);
    fill(
        s,
        &[
            (x - 25., y - 40.),
            (x + 25., y - 40.),
            (x + 19., y),
            (x - 19., y),
        ],
        tone,
    );
    super::cards::oval(s, x, y - 41., 26., 8., IVORY);
    super::cards::oval(s, x, y - 43., 22., 5., [112, 63, 55]);
}

fn cable_car(s: &mut Scene, x: f32, y: f32, hooked: bool) {
    s.circle(x, y - 21., 13., DEEP);
    s.circle(x, y - 21., 7., IVORY);
    s.line(
        (x, y - 15.),
        (x, y + 31.),
        7.,
        if hooked { GOLD } else { DEEP },
    );
    s.rect(x - 79., y + 35., 158., 75., DEEP);
    s.rect(x - 73., y + 40., 146., 65., TERRA);
    for n in 0..5 {
        s.rect(x - 70., y + 46. + n as f32 * 11., 140., 3., WOOD);
    }
    s.rect(x - 84., y + 31., 168., 10., CREAM);
    for dx in [-42., 29.] {
        s.rect(x + dx - 11., y + 47., 25., 43., AMBER);
        s.circle(x + dx, y + 94., 4., INK);
    }
    s.rect(x - 43., y + 61., 86., 24., IVORY);
}

fn speaker(s: &mut Scene, x: f32, y: f32, live: bool) {
    s.rect(x - 52., y - 76., 104., 153., INK);
    s.rect(x - 45., y - 69., 90., 137., SLATE);
    for (y, radius) in [(y - 35., 18.), (y + 22., 34.)] {
        s.circle(x, y, radius, INK);
        s.circle(x, y, radius - 5., [111, 155, 159]);
        s.circle(x, y, radius * 0.53, DEEP);
        s.circle(x, y, radius * 0.26, [85, 112, 120]);
    }
    s.circle(x + 33., y - 56., 5., if live { GOLD } else { DEEP });
    if live {
        for i in 0..3 {
            s.line(
                (x + 58., y - 20. + 22. * i as f32),
                (x + 75. + i as f32 * 8., y - 34. + 34. * i as f32),
                4.,
                GOLD,
            );
        }
    }
}

fn chair(s: &mut Scene, x: f32, y: f32) {
    for dx in [-31., 30.] {
        s.line((x + dx, y - 82.), (x + dx * 1.24, y + 34.), 9., WOOD);
    }
    for n in 0..3 {
        s.rect(x - 35., y - 75. + n as f32 * 15., 70., 8., AMBER);
    }
    s.rect(x - 39., y - 15., 78., 12., TERRA);
}

pub(super) fn delivery(s: &mut Scene, city: City, step: usize, lights: u8, solved: bool) {
    bench(s);
    match city {
        Nairobi => {
            for (i, x) in [207., 292., 377.].into_iter().enumerate() {
                cup(s, x, 453. - i as f32 * 10., [139, 187, 203]);
            }
            s.rect(537., 405., 139., 47., DEEP);
            s.rect(543., 407., 127., 35., SLATE);
            s.circle(
                560.,
                424.,
                5.,
                if step > 0 || solved { GOLD } else { CREAM },
            );
            s.line((676., 423.), (730., 426.), 4., WOOD);
            s.rect(723., 282., 123., 141., DEEP);
            s.rect(
                731.,
                293.,
                107.,
                115.,
                if solved { GOLD } else { [96, 123, 130] },
            );
            s.rect(770., 260., 26., 23., AMBER);
            if solved {
                fill(
                    s,
                    &[(738., 410.), (831., 410.), (883., 478.), (673., 478.)],
                    [246, 185, 113],
                );
            }
        }
        CapeTown => {
            s.line((108., 214.), (904., 353.), 5., DEEP);
            s.line((115., 208.), (896., 346.), 2., CREAM);
            for (x, y) in [(114., 209.), (892., 342.)] {
                s.rect(x - 8., y, 18., 470. - y, WOOD);
                for i in 0..3 {
                    s.rect(x - 8., y + 10. + 19. * i as f32, 18., 8., IVORY);
                }
            }
            let x = if solved {
                807.
            } else {
                334. + (step as f32 * 22.)
            };
            cable_car(s, x, 229. + x * 0.174 - 17., step != 0 || solved);
            flowers(s, 141., 458., 110., [208, 117, 138]);
        }
        Rio => {
            for (i, x) in [261., 501., 741.].into_iter().enumerate() {
                speaker(
                    s,
                    x,
                    383.,
                    if solved {
                        i != 1
                    } else {
                        lights & (1 << i) != 0
                    },
                );
            }
        }
        BuenosAires => {
            chair(s, 679., 456.);
            s.rect(193., 345., 210., 88., WOOD);
            s.rect(185., 338., 225., 16., AMBER);
            super::cards::oval(s, 295., 334., 69., 16., IVORY);
            super::cards::oval(s, 295., 327., 52., 12., CREAM);
            if step > 0 || solved {
                s.circle(295., 319., 7., GOLD);
            }
            if solved {
                s.line((653., 393.), (695., 443.), 17., [103, 174, 211]);
                s.line((653., 393.), (632., 434.), 13., [103, 174, 211]);
            }
            cup(s, 411., 453., TEAL);
        }
        _ => unreachable!("southern delivery"),
    }
}

pub(super) fn prop(s: &mut Scene, city: City, step: usize, finished: bool) {
    bench(s);
    for (i, x) in [306., 500., 694.].into_iter().enumerate() {
        let y = 307. + (i % 2) as f32 * 14.;
        s.rect(x - 79., y - 3., 158., 151., DEEP);
        s.rect(x - 74., y, 148., 141., IVORY);
        s.rect(
            x - 64.,
            y + 10.,
            128.,
            101.,
            if i < step || finished {
                GOLD
            } else {
                [150, 183, 179]
            },
        );
        match city {
            Nairobi => match i {
                0 => cup(s, x, y + 92., [110, 173, 201]),
                1 => {
                    for j in 0..5 {
                        s.rect(
                            x - 51. + 15. * j as f32,
                            y + 84. - 13. * j as f32,
                            24.,
                            16.,
                            SLATE,
                        );
                    }
                    s.line((x - 51., y + 70.), (x + 30., y + 12.), 8., TEAL);
                }
                _ => {
                    s.rect(x - 24., y + 30., 48., 55., WOOD);
                    s.rect(x - 18., y + 37., 36., 39., AMBER);
                    s.circle(x, y + 55., 12., IVORY);
                }
            },
            CapeTown => {
                let wing = if i == 0 { 39. } else { 15. };
                s.line((x - wing, y + 46.), (x, y + 67.), 9., IVORY);
                s.line((x, y + 67.), (x + wing, y + 46.), 9., IVORY);
                s.line((x - 42., y + 92.), (x + 42., y + 92.), 7., TERRA);
                s.circle(x, y + 62., 11., IVORY);
            }
            Rio => {
                for j in 0..4 {
                    s.rect(x - 50., y + 35. + 13. * j as f32, 100., 2., SLATE);
                }
                for j in 0..3 {
                    super::cards::note(
                        s,
                        x - 39. + j as f32 * 39.,
                        y + 75. - (i * 2 + j * 3) as f32,
                        INK,
                    );
                }
            }
            BuenosAires => {
                s.rect(x - 44., y + 38., 88., 56., TERRA);
                for dx in [-29., 1., 29.] {
                    s.circle(x + dx, y + 65., 11., CREAM);
                    s.rect(x + dx - 8., y + 76., 16., 16., WOOD);
                }
                if i < step || finished {
                    s.line((x + 40., y + 19.), (x + 57., y + 54.), 9., [90, 168, 202]);
                }
            }
            _ => unreachable!("southern return art"),
        }
        s.rect(x - 50., y + 122., 100., 3., WOOD);
    }
}

pub(super) fn outing(s: &mut Scene, city: City, controls: [bool; 2], card: Option<Card>) {
    let [one, two] = controls;
    match city {
        Nairobi => {
            facade(s, 37., 211., 230., 3, [75, 121, 124]);
            facade(s, 739., 191., 227., 3, TERRA);
            s.rect(0., 455., 1000., 145., [127, 84, 80]);
            for (x, y) in [(160., 454.), (255., 498.), (763., 497.), (838., 452.)] {
                chair(s, x, y);
            }
            let x = if one || card.is_some() { 335. } else { 265. };
            s.line((x - 7., 255.), (x - 7., 456.), 7., WOOD);
            s.line((x + 331., 252.), (x + 331., 456.), 7., WOOD);
            fill(
                s,
                &[
                    (x, 264.),
                    (x + 323., 264.),
                    (x + 323., 424.),
                    (x + 148., if two || card.is_some() { 424. } else { 460. }),
                    (x, 424.),
                ],
                IVORY,
            );
            for i in 0..4 {
                if two || i < 2 || card.is_some() {
                    s.circle(
                        x + [3., 321., 3., 321.][i],
                        [268., 268., 420., 420.][i],
                        6.,
                        RED,
                    );
                }
            }
            if let Some(card) = card {
                let centre = x + 160.;
                let tone = [86, 88, 108];
                if card == Card::Laughter {
                    s.circle(centre, 354., 44., tone);
                    s.line((centre - 51., 344.), (centre + 48., 315.), 14., tone);
                    s.rect(centre - 27., 299., 49., 36., tone);
                } else {
                    for n in 0..6 {
                        s.rect(
                            centre - 82. + n as f32 * 22.,
                            383. - n as f32 * 14.,
                            22.,
                            n as f32 * 14. + 12.,
                            tone,
                        );
                    }
                }
            }
        }
        CapeTown => {
            fill(
                s,
                &[
                    (0., 330.),
                    (156., 317.),
                    (503., 392.),
                    (775., 426.),
                    (1000., 462.),
                    (1000., 600.),
                    (0., 600.),
                ],
                [101, 112, 100],
            );
            fill(
                s,
                &[
                    (0., 389.),
                    (110., 360.),
                    (446., 424.),
                    (663., 479.),
                    (1000., 533.),
                    (1000., 600.),
                    (0., 600.),
                ],
                [146, 125, 107],
            );
            for n in 0..13 {
                let x = 30. + (n * 87 % 918) as f32;
                let y = 456. + (n * 13 % 94) as f32;
                s.line((x, y), (x + 46., y - 5.), 3., [172, 150, 127]);
            }
            facade(s, 96., 289., 185., 2, TERRA);
            facade(s, 732., 334., 173., 2, [86, 143, 139]);
            let shift = if card.is_some() { 166. } else { 0. };
            let x = 337. + shift;
            s.line((117., 225.), (866., 376.), 4., CREAM);
            for (x, y) in [(117., 222.), (866., 373.)] {
                s.rect(x - 8., y, 16., 481. - y, WOOD);
                s.rect(x - 8., y + 14., 16., 15., IVORY);
                s.rect(x - 8., y + 39., 16., 15., IVORY);
            }
            cable_car(s, x, 268. + shift * 0.2, two || card.is_some());
            let w = if one || card.is_some() { 657. } else { 295. };
            s.line((w, 251. + (w - 295.) * 0.18), (w, 381.), 5., INK);
            s.rect(w - 22., 376., 44., 46., SLATE);
            if card == Some(Card::Gull) {
                s.line((x - 21., 366.), (x, 378.), 5., TEAL);
                s.line((x, 378.), (x + 18., 366.), 5., TEAL);
            } else if card == Some(Card::Sign) {
                s.line((x - 26., 371.), (x + 22., 371.), 6., TEAL);
                s.line((x + 22., 371.), (x + 11., 362.), 5., TEAL);
            }
        }
        Rio => {
            fill(
                s,
                &[
                    (412., 301.),
                    (605., 301.),
                    (1000., 578.),
                    (1000., 600.),
                    (0., 600.),
                    (0., 577.),
                ],
                [120, 112, 123],
            );
            for i in 0..12 {
                let y = 329. + i as f32 * 24.;
                let w = 114. + i as f32 * 32.;
                s.line((500. - w, y), (500. + w, y), 2., [152, 140, 146]);
                for j in -2..=2 {
                    let x = 500. + f32::from(j as i16) * (29. + i as f32 * 16.);
                    s.rect(x, y + 2., 2., 16., [148, 137, 143]);
                }
            }
            for (x, color) in [(45., TERRA), (650., [96, 141, 130])] {
                facade(s, x, 206., 305., 3, color);
                for i in 0..13 {
                    let x = x + i as f32 * 22.;
                    s.line((x, 368.), (x, 419.), 5., INK);
                }
                s.line((x - 6., 368.), (x + 298., 368.), 7., INK);
                s.line((x - 6., 419.), (x + 298., 419.), 7., DEEP);
            }
            s.rect(
                if two || card.is_some() { 673. } else { 772. },
                260.,
                43.,
                100.,
                CRIMSON,
            );
            let drum = if one || card.is_some() { 295. } else { 167. };
            s.rect(drum - 30., 336., 60., 51., AMBER);
            super::cards::oval(s, drum, 337., 31., 11., IVORY);
            for offset in [-17., 0., 17.] {
                s.line((drum + offset, 343.), (drum + offset - 7., 382.), 3., WOOD);
            }
            s.circle(855., 337., 30., GOLD);
            s.circle(855., 337., 23., IVORY);
            if let Some(c) = card {
                let from = if c == Card::Palms { 360. } else { 641. };
                for n in 0..5 {
                    super::cards::note(
                        s,
                        from + n as f32 * (500. - from) / 5.,
                        356. - 10. * n as f32,
                        IVORY,
                    );
                }
            }
        }
        BuenosAires => {
            s.rect(0., 320., 1000., 280., [120, 70, 67]);
            facade(s, 125., 208., 733., 3, TERRA);
            fill(
                s,
                &[(61., 464.), (939., 464.), (1000., 600.), (0., 600.)],
                [154, 93, 81],
            );
            for n in 0..7 {
                let y = 469. + n as f32 * 18.;
                s.line((0., y), (1000., y), 2., [112, 71, 70]);
                for x in (18..1000).step_by(88) {
                    s.line(
                        (x as f32 + (n % 2) as f32 * 41., y),
                        (x as f32 + (n % 2) as f32 * 41. - 6., y + 16.),
                        2.,
                        [112, 71, 70],
                    );
                }
            }
            for x in [146., 821.] {
                s.rect(x, 420., 45., 39., WOOD);
                flowers(s, x, 416., 45., AMBER);
            }
            for x in [307., 692.] {
                chair(s, x, 463.);
            }
            s.rect(410., 402., 180., 77., WOOD);
            s.rect(395., 397., 210., 10., AMBER);
            let key = if one || card.is_some() { 527. } else { 743. };
            s.circle(key, 358., 10., GOLD);
            s.circle(key, 358., 4., WOOD);
            s.line((key + 7., 362.), (key + 23., 371.), 5., GOLD);
            s.line((key + 19., 368.), (key + 16., 374.), 3., GOLD);
            let fan = if two || card.is_some() { 651. } else { 820. };
            s.line((fan, 383.), (fan, 429.), 7., SLATE);
            s.circle(fan, 377., 39., DEEP);
            s.circle(fan, 377., 33., [133, 162, 155]);
            for n in 0..3 {
                let a = n as f32 * std::f32::consts::TAU / 3.;
                s.line(
                    (fan, 377.),
                    (fan + 22. * a.cos(), 377. + 22. * a.sin()),
                    12.,
                    SLATE,
                );
            }
            s.circle(fan, 377., 7., GOLD);
            match card {
                Some(Card::Scorecard) => {
                    s.rect(457., 406., 92., 36., IVORY);
                    s.line((468., 418.), (506., 416.), 3., WOOD);
                    s.line((506., 431.), (539., 425.), 3., WOOD);
                }
                Some(Card::Doubles) => {
                    for x in [458., 543.] {
                        s.circle(x, 417., 18., RED);
                    }
                }
                _ => {}
            }
        }
        _ => unreachable!("southern city adventure art"),
    }
    bulbs(s, (36., 27.), (967., 33.), 42., 1.13);
}
