//! A flat ink and gouache Christmas card. All geometry is in the engine's
//! 1000 by 600 safe area. No drawing code holds a mutable game reference.
mod bike;
mod cards;
mod district;
mod home;
mod outing;
pub(crate) mod press;
pub(crate) use home::homecoming;
pub(crate) use outing::{outing, reply};
pub(crate) mod mail;
mod southern;
pub(crate) mod stops;
mod transit;
mod workshop;
use crate::{weather::Sky, City, Page, Run};
use hearken::visuals::{Color, Scene};
pub(crate) use workshop::{lamp, workshop};

const INK: Color = [18, 24, 54];
const IVORY: Color = [255, 247, 219];
const GOLD: Color = [255, 195, 88];
const CRIMSON: Color = [162, 28, 61];
const RED: Color = [238, 58, 66];
const TEAL: Color = [69, 199, 188];

fn blend(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| (a[i] as f32 * (1. - t) + b[i] as f32 * t) as u8)
}

fn star(s: &mut Scene, x: f32, y: f32, k: f32) {
    s.line((x - k, y), (x + k, y), k * 0.32, GOLD);
    s.line((x, y - k * 1.4), (x, y + k * 1.4), k * 0.32, IVORY);
    s.circle(x, y, k * 0.45, IVORY);
}

fn sky(s: &mut Scene, t: f32, city: City, utc: Option<i32>) {
    use City::*;
    let (top, mid, low) = match city {
        Tokyo | Montreal | Reykjavik | Vancouver => ([12, 32, 70], [41, 94, 134], [142, 211, 195]),
        Nairobi => ([19, 43, 73], [89, 77, 132], [239, 164, 119]),
        CapeTown => ([22, 55, 87], [80, 133, 151], [224, 173, 153]),
        Rio => ([22, 44, 79], [76, 120, 142], [244, 167, 127]),
        BuenosAires => ([34, 35, 73], [113, 78, 120], [249, 179, 132]),
        Sydney | Honolulu | Manila => ([39, 43, 90], [151, 72, 117], [255, 191, 110]),
        London | Istanbul | NewYork => ([16, 24, 60], [63, 63, 114], [233, 136, 105]),
        _ => ([24, 29, 73], [106, 79, 134], [255, 164, 123]),
    };
    let daylight = utc.map_or(0., |utc| {
        let local = city.local(utc).rem_euclid(1440);
        let (rise, set) = city.sunlight();
        ((local - rise).min(set - local) as f32 / 48. + 0.5).clamp(0., 1.)
    });
    for i in 0..75 {
        let p = i as f32 / 75.;
        let night = if p < 0.55 {
            blend(top, mid, p / 0.55)
        } else {
            blend(mid, low, (p - 0.55) / 0.45)
        };
        let day = blend([58, 126, 179], [253, 195, 138], p);
        s.rect(0., i as f32 * 4., 1000., 9., blend(night, day, daylight));
    }
    if daylight < 0.76 {
        for i in 0..65 {
            let x = (i * 191 % 970 + 15) as f32;
            let y = (i * i * 17 % 191 + 14) as f32;
            if i % 9 == 0 {
                star(s, x, y, 5.);
            } else {
                s.circle(x, y, 1.1 + (i % 3) as f32 * 0.5, IVORY);
            }
        }
    }
    let cx = match city {
        Honolulu | Reykjavik => 555.,
        Sydney => 807.,
        Manila => 631.,
        _ => 777.,
    };
    let cy = 115. + (city as u8 % 4) as f32 * 10. - daylight * 18.;
    for (r, c) in [
        (66., mid),
        (56., blend(mid, low, 0.52)),
        (49., [255, 197, 144]),
        (44., IVORY),
    ] {
        s.circle(
            cx,
            cy,
            r,
            blend(c, if r > 50. { [245, 192, 141] } else { IVORY }, daylight),
        );
    }
    for i in 0..7 {
        let x = 86. + (i as f32 * 257. + t * 1.8) % 802.;
        let y = 142. + (i * 31 % 106) as f32;
        s.line((x - 66., y), (x + 69., y), 5., [221, 148, 164]);
        s.line((x - 27., y - 7.), (x + 35., y - 7.), 9., [221, 148, 164]);
    }
}

fn bulbs(s: &mut Scene, a: (f32, f32), b: (f32, f32), drop: f32, k: f32) {
    let mut last = a;
    for i in 1..=12 {
        let u = i as f32 / 12.;
        let p = (
            a.0 + (b.0 - a.0) * u,
            a.1 + (b.1 - a.1) * u + drop * 4. * u * (1. - u),
        );
        s.line(last, p, 2. * k, INK);
        s.circle(p.0, p.1 + 5. * k, k * 5., [GOLD, TEAL, RED, IVORY][i % 4]);
        last = p;
    }
}

fn skyline(s: &mut Scene, city: City) {
    for layer in 0..2 {
        for i in 0..32 {
            let h = ((i * 47 + city as i32 * 31) % 91) as f32 + 40. - layer as f32 * 27.;
            let x = i as f32 * 31. + layer as f32 * 8.;
            s.rect(
                x,
                308. - h,
                31.,
                h,
                if layer == 0 {
                    [102, 70, 116]
                } else {
                    [44, 47, 86]
                },
            );
            for j in 0..(h / 14.) as i32 {
                if (i + j) % 3 != 1 {
                    s.rect(x + 5., 315. - h + 14. * j as f32, 11., 4., GOLD);
                }
            }
        }
    }
    match city {
        City::Auckland => {
            for (y, w) in [(55., 4.), (98., 8.), (147., 14.), (171., 28.), (184., 20.)] {
                s.rect(306. - w / 2., y, w, 320. - y, INK);
            }
            for (y, w, c) in [
                (130., 34., INK),
                (158., 55., INK),
                (163., 50., GOLD),
                (169., 43., INK),
                (177., 37., TEAL),
            ] {
                s.rect(306. - w / 2., y, w, 6., c);
            }
            s.circle(306., 54., 4., RED);
        }
        City::Sydney => {
            for i in 0..=34 {
                let p = i as f32 / 34.;
                let x = 64. + p * 475.;
                let y = 254. - (p * std::f32::consts::PI).sin() * 119.;
                s.line((x, y), (x, 278.), 4., INK);
                if i > 0 {
                    let y0 = 254. - ((p - 1. / 34.) * std::f32::consts::PI).sin() * 119.;
                    s.line((x - 14., y0), (x, y), 14., INK);
                    s.line((x - 14., y0 + 21.), (x, y + 21.), 5., INK);
                }
            }
            for x in [68., 496.] {
                s.rect(x, 213., 35., 104., INK);
                s.rect(x + 5., 225., 24., 6., GOLD);
            }
            s.rect(0., 271., 590., 15., INK);
            for (x, y, sign) in [
                (570., 216., 1.),
                (651., 166., 1.),
                (842., 192., -1.),
                (930., 229., -1.),
            ] {
                for j in 0..40 {
                    let u = j as f32 / 40.;
                    let h = 292. - y;
                    s.rect(
                        x + sign * u * 86.,
                        y + u * u * h,
                        5.,
                        h * (1. - u * u),
                        if j < 16 { IVORY } else { [252, 192, 143] },
                    );
                }
            }
            s.rect(539., 291., 420., 18., [201, 91, 78]);
        }
        _ => district::landmark(s, city),
    }
}

fn ocean(s: &mut Scene, t: f32) {
    for i in 0..60 {
        let u = i as f32 / 60.;
        s.rect(
            0.,
            303. + u * 300.,
            1000.,
            6.,
            blend([49, 131, 157], [21, 35, 77], u),
        );
    }
    for i in 0..100 {
        let u = ((i * 43) as f32 * 0.01 + t * 0.021) % 1.;
        let x = (i * 113 % 914 + 24) as f32;
        let y = 314. + u * u * 275.;
        s.line(
            (x, y),
            (x + 21. + u * 39., y),
            2. + u * 1.7,
            if (x - 770.).abs() < 60. {
                GOLD
            } else {
                [84, 162, 179]
            },
        );
    }
}

fn hills(s: &mut Scene, t: f32) {
    s.rect(0., 301., 1000., 299., [54, 85, 105]);
    for j in 0..4 {
        let c = [[65, 112, 127], [38, 89, 106], [31, 71, 97], [24, 54, 81]][j];
        for i in 0..6 {
            let x = ((i as f32 * 210. + j as f32 * 71. + t * (j + 1) as f32 * 3.0) % 1260.) - 110.;
            let y = 328. + j as f32 * 82. + (i * j % 5) as f32 * 11.;
            oval_hill(s, x, y, c);
        }
    }
    for i in 0..64 {
        let f = (i as f32 * 0.117 + t * 0.037) % 1.;
        let x = ((i * 131 % 1000) as f32 - 500.) * (0.7 + f * f * 0.44) + 500.;
        s.rect(
            x,
            335. + 230. * f * f,
            4. + 4. * f,
            2. + 2. * f,
            if i % 3 == 0 { GOLD } else { IVORY },
        );
    }
}

fn oval_hill(s: &mut Scene, x: f32, y: f32, c: Color) {
    for j in 0..32 {
        let k = j as f32 / 31.;
        let w = 153. * (k * (2. - k)).sqrt();
        s.rect(x - w, y - 54. + k * 102., w * 2., 4., c);
    }
}

fn house(s: &mut Scene, x: f32, y: f32, k: f32, flip: f32) {
    let w = k * 126.;
    let roof = y - 92. * k;
    s.rect(x - w / 2., roof, w, 92. * k, [120, 73, 99]);
    for i in 0..14 {
        let v = i as f32 / 14.;
        s.rect(
            x - w * 0.58 * v,
            roof + (v - 1.) * 50. * k,
            w * 1.16 * v,
            k * 5.,
            INK,
        );
    }
    s.rect(x - w * 0.58, roof, w * 1.16, k * 8., CRIMSON);
    s.rect(x - 41. * k, y - 56. * k, k * 34., k * 32., GOLD);
    s.rect(x - 26. * k, y - 56. * k, k * 4., k * 32., INK);
    s.rect(x + 11. * k, y - 61. * k, k * 29., k * 61., INK);
    bulbs(
        s,
        (x - w * 0.54, roof),
        (x + w * 0.54, roof),
        14. * k,
        0.65 * k,
    );
    let post = x - flip * 82. * k;
    s.rect(post - k * 4., y - 177. * k, 8. * k, 177. * k, INK);
    s.circle(post, y - 174. * k, 17. * k, GOLD);
    s.circle(post, y - 174. * k, 10. * k, IVORY);
}

// Pull away from the street in the same 2.55 seconds as the tyres and
// locks. Keep the skyline steady so acceleration doesn't move the text.
fn recede(shape: &mut hearken::visuals::Shape, depth: f32) {
    use hearken::visuals::Shape::*;
    let k = 1. - 0.69 * depth;
    let move_point = |x: &mut f32, y: &mut f32| {
        *x = 500. + (*x - 500.) * k;
        *y = 302. + (*y - 302.) * k + depth * 308.;
    };
    match shape {
        Rect { x, y, w, h, .. } => {
            move_point(x, y);
            *w *= k;
            *h *= k;
        }
        Circle { x, y, r, .. } => {
            move_point(x, y);
            *r *= k;
        }
        Line {
            from, to, width, ..
        } => {
            move_point(&mut from.0, &mut from.1);
            move_point(&mut to.0, &mut to.1);
            *width *= k;
        }
        Label { x, y, .. } => move_point(x, y),
    }
}

fn quay(s: &mut Scene, k: f32) {
    if k <= 0. {
        return;
    }
    for i in 0..60 {
        let f = i as f32 / 60.;
        let w = (82. + 226. * f) * k;
        let y = 601. - (1. - f) * k * 287.;
        s.rect(500. - w, y, w * 2., 6., [63, 50, 78]);
        if i % 7 == 0 {
            for d in [-1., 1.] {
                s.circle(500. + d * w, y, 4. + f * 2., IVORY);
            }
        }
    }
}

fn road(s: &mut Scene, t: f32, city: City, f: f32, airborne: bool) {
    let quay = matches!(
        city,
        City::Auckland | City::Sydney | City::Vancouver | City::Istanbul
    );
    // The sea or hills are already behind the receding road in flight.
    // Follow the shoreline under the houses instead of shrinking a second
    // rectangle of water (and a second ferry) into the sky.
    if airborne {
        for i in 0..60 {
            let u = i as f32 / 60.;
            let y = 302. + 298. * u;
            let w = 182. + u * 351. + (9. * u).sin() * 15.;
            let left = if quay { 0. } else { w };
            s.rect(500. - left, y, w + left, 6., [26, 73, 83]);
            s.rect(500. + w, y, 5., 6., TEAL);
        }
    } else if quay {
        ocean(s, t * 0.3);
        s.rect(500., 302., 500., 298., [26, 73, 83]);
        // Cross the left side of the view with the spatial ferry whistle.
        if (0.18..0.82).contains(&f) {
            let x = 62. + (f - 0.51) * 780.;
            ferry(s, x);
        }
    } else {
        s.rect(0., 302., 1000., 298., [26, 73, 83]);
    }
    for i in 0..100 {
        let u = i as f32 / 100.;
        let width = 51. + u * 363.;
        let y = 302. + u * 298.;
        s.rect(
            500. - width,
            y,
            width * 2.,
            4.,
            blend([95, 74, 100], [39, 40, 76], u),
        );
        for d in [-1., 1.] {
            s.rect(500. + d * width - 3., y, 6. + u * 6., 4., GOLD);
        }
    }
    for i in 0..10 {
        let u = (i as f32 * 0.1 + t * 0.38) % 1.;
        let y = 305. + u * u * 271.;
        s.rect(498. - u * 5., y, 5. + u * 10., 2. + u * 20., IVORY);
    }
    for i in 0..4 {
        let p = (i as f32 + (t * 0.6).fract()) / 4.;
        let u = p * p;
        let k = 0.3 + u * 1.05;
        for d in [-1., 1.] {
            if quay && d < 0. {
                continue;
            }
            let x = 500. + d * (88. + u * 325.);
            house(s, x, 318. + u * 216., k, d);
        }
    }
}

fn garden(s: &mut Scene, open: f32, reunited: bool) {
    sky(s, 0., City::Auckland, None);
    skyline(s, City::Auckland);
    s.rect(0., 300., 1000., 300., [38, 87, 89]);
    house(s, 652., 368., 1.93, 1.);
    for x in [120., 825.] {
        s.rect(x, 205., 28., 251., [68, 44, 65]);
        for i in 0..8 {
            let a = i as f32 * 2.4;
            let pos = (x + 20. + 58. * a.cos(), 202. + 64. * a.sin());
            s.circle(pos.0, pos.1, 69., [21, 65, 74]);
            s.circle(pos.0 + 16., pos.1 - 12., 16., CRIMSON);
            s.circle(pos.0 + 21., pos.1 - 17., 9., RED);
        }
    }
    for i in 0..29 {
        let p = i as f32 / 29.;
        s.rect(
            430. - p * 110.,
            360. + p * 240.,
            153. + p * 180.,
            10.,
            [195, 131, 102],
        );
    }
    for i in 0..27 {
        let x = 12. + i as f32 * 37.;
        let moving = (9..=17).contains(&i);
        let x = if moving {
            x - (x - 344.) * open * 0.76
        } else {
            x
        };
        let c = if moving {
            [43, 123, 158]
        } else {
            [241, 213, 164]
        };
        s.rect(x, 372., 26., 144., c);
        s.circle(x + 13., 372., 13., c);
    }
    s.rect(340., 412., 321. - open * 240., 15., INK);
    s.rect(340., 478., 321. - open * 240., 13., INK);
    bulbs(s, (65., 70.), (941., 70.), 91., 1.65);
    if open > 0. {
        let x = 609. - open * 192.;
        s.circle(x, 407., 19., GOLD);
        s.rect(x - 19., 407., 38., 21., GOLD);
        s.rect(x - 25., 423., 50., 7., IVORY);
        s.circle(x, 436., 6., GOLD);
        star(s, x + 38., 390., 10.);
        if reunited {
            // Grandpa kneels, Maia meets him in the opening.
            for (cx, cy, hair, coat) in [(554., 392., IVORY, TEAL), (506., 426., INK, RED)] {
                s.line((cx - 8., cy + 42.), (cx - 11., 510.), 12., INK);
                s.line((cx + 9., cy + 42.), (cx + 14., 510.), 12., INK);
                s.circle(cx, cy + 35., 25., coat);
                s.circle(cx, cy - 6., 22., hair);
                s.circle(cx, cy, 18., [190, 123, 88]);
                s.circle(cx, cy - 10., 16., hair);
            }
            s.line((565., 427.), (517., 452.), 14., TEAL);
            s.line((501., 459.), (544., 442.), 11., RED);
        }
    }
}

fn gift(s: &mut Scene, choice: usize) {
    // The parcel lid doubles as the gift tray.
    s.rect(320., 443., 360., 130., CRIMSON);
    s.rect(312., 431., 376., 24., GOLD);
    s.rect(328., 455., 344., 109., INK);
    match choice {
        0 => {
            for j in 0..12 {
                let x = 389. + j as f32 * 17.;
                s.rect(x, 477., 18., 55., if j % 2 == 0 { RED } else { TEAL });
            }
            for d in [376., 594.] {
                for j in 0..5 {
                    s.rect(d, 480. + j as f32 * 11., 13., 6., IVORY);
                }
            }
        }
        1 => {
            s.circle(500., 466., 11., GOLD);
            s.circle(500., 496., 29., GOLD);
            s.rect(471., 496., 58., 28., GOLD);
            s.rect(458., 524., 84., 11., [247, 160, 77]);
            s.circle(500., 540., 8., IVORY);
            star(s, 482., 486., 9.);
        }
        _ => {
            s.line((414., 530.), (585., 530.), 23., RED);
            s.line((487., 461.), (487., 519.), 6., GOLD);
            for i in 0..16 {
                s.rect(494., 463. + 3. * i as f32, 6. + i as f32 * 4., 5., IVORY);
            }
        }
    }
}

fn frame(s: &mut Scene) {
    // The renderer also draws the text panel. Keep travelling scenery and
    // any falling snow strictly within the card, even in a tall window.
    use hearken::visuals::Shape::*;
    s.shapes.retain_mut(|shape| match shape {
        Rect { x, y, w, h, .. } => {
            let right = (*x + *w).min(1000.);
            let bottom = (*y + *h).min(600.);
            *x = x.max(0.);
            *y = y.max(0.);
            *w = right - *x;
            *h = bottom - *y;
            *w > 0. && *h > 0.
        }
        Circle { x, y, r, .. } => {
            *r = r.min(*x).min(1000. - *x).min(*y).min(600. - *y);
            *r > 0.
        }
        Line {
            from, to, width, ..
        } => {
            let m = *width * 0.5;
            if from.1.min(to.1) > 600. || from.0.min(to.0) > 1000. || from.0.max(to.0) < 0. {
                return false;
            }
            for p in [from, to] {
                p.0 = p.0.clamp(m, 1000. - m);
                p.1 = p.1.clamp(m, 600. - m);
            }
            true
        }
        Label { .. } => true,
    });
    for (x, y, w, h) in [
        (0., 0., 1000., 9.),
        (0., 591., 1000., 9.),
        (0., 0., 9., 600.),
        (991., 0., 9., 600.),
    ] {
        s.rect(x, y, w, h, IVORY);
    }
    for i in 0..35 {
        for y in [0., 591.] {
            s.rect(
                14. + i as f32 * 28.,
                y,
                14.,
                9.,
                if i % 2 == 0 { RED } else { TEAL },
            );
        }
    }
}

pub fn title(s: &mut Scene) {
    sky(s, 0., City::Auckland, None);
    skyline(s, City::Auckland);
    ocean(s, 0.);
    bulbs(s, (14., 30.), (985., 30.), 58., 1.35);
    bike::santa(s, 1., 0., [1., 1.], 0.);
    frame(s);
}

pub fn letter(s: &mut Scene, city: City) {
    if city == City::Auckland {
        garden(s, 0., false);
        cards::envelope(s);
    } else {
        let run = Run {
            page: Page::Letter,
            at: city,
            ..Run::default()
        };
        cards::illustrate(s, city, Some(&run));
    }
    frame(s);
}

pub fn postcard(s: &mut Scene, city: City) {
    if city == City::Auckland {
        garden(s, 1., true);
    } else {
        cards::illustrate(s, city, None);
    }
    frame(s);
}

fn ferry(s: &mut Scene, x: f32) {
    s.rect(x, 415., 216., 25., GOLD);
    s.rect(x + 27., 375., 155., 40., IVORY);
    s.rect(x + 54., 351., 84., 24., TEAL);
    for i in 0..6 {
        s.rect(x + 34. + i as f32 * 24., 382., 17., 19., INK);
    }
    s.line((x - 8., 442.), (x + 235., 442.), 5., IVORY);
}

pub fn play(s: &mut Scene, r: &Run, reduced: bool, weather: Sky) {
    use Page::*;
    let t = if reduced { 0. } else { r.elapsed as f32 };
    let f = if reduced { 0. } else { r.fraction() };
    match r.page {
        SantaMoment | SantaReply | Porch | Promise => {
            southern::santa(s, r);
            return;
        }
        Press => {
            press::draw(s, r.desk.unwrap(), r.cursor);
            return;
        }
        Encounter | Souvenir => {
            stops::picture(
                s,
                r.chart.via.unwrap(),
                r.chart.activity.as_ref(),
                if r.page == Souvenir {
                    r.echoes.last().copied()
                } else {
                    None
                },
                r.cursor,
                r,
            );
            return;
        }
        Letter if r.returning() => {
            mail::letter(s, r.at, r.round.guide());
            return;
        }
        Letter => {
            letter(s, r.at);
            return;
        }
        Delivery if r.at_desk() => {
            mail::desk(s, r);
            return;
        }
        Thanks if r.at_receipt() => {
            mail::card(s, r.round.stamp(r.at).unwrap());
            return;
        }
        Postcard if r.returning() && r.round.last(r.at).is_some() => {
            mail::card(s, r.round.last(r.at).unwrap());
            return;
        }
        Delivery | Thanks => {
            cards::illustrate(s, r.at, Some(r));
        }
        Radio | Reply => {
            sky(s, t, r.location(), Some(r.time()));
            if r.sea_leg() {
                ocean(s, t);
            } else {
                hills(s, t);
            }
            cards::radio(
                s,
                500.,
                402.,
                if r.page == Radio { 1 + 2 * r.cursor } else { 2 },
            );
            for i in 0..16 {
                let x = 223. + i as f32 * 35.;
                let h = 4. + ((i * 37 + 9) % 54) as f32;
                s.line(
                    (x, 188. - h),
                    (x, 188. + h),
                    9.,
                    if i % 3 == 0 { GOLD } else { TEAL },
                );
            }
        }
        Gift | Place | Reunion => {
            let open = if r.page == Reunion {
                if reduced {
                    1.
                } else {
                    ((t - 1.35) * 1.2).clamp(0., 1.)
                }
            } else {
                0.
            };
            garden(s, open, r.page == Reunion && (reduced || t >= 4.64));
            if r.page == Gift {
                gift(s, r.cursor);
            }
        }
        Postcard | Home | End => {
            postcard(s, r.at);
            return;
        }
        _ => {
            let clock = if reduced { r.utc } else { r.time() };
            sky(
                s,
                t,
                if reduced && r.page == Flight {
                    r.at
                } else {
                    r.location()
                },
                Some(clock),
            );
            let in_air = matches!(r.page, Flight | Approach | Landing);
            let lift = if reduced {
                match r.page {
                    Lift | Flight | Approach => 1.,
                    _ => 0.,
                }
            } else {
                r.altitude().min(1.)
            };
            if r.page != Flight || f > 0.74 {
                let first = s.shapes.len();
                skyline(s, if in_air { r.target } else { r.at });
                if r.page == Flight {
                    let k = ((f - 0.74) / 0.26).clamp(0., 1.);
                    for shape in &mut s.shapes[first..] {
                        // Rise into view behind the horizon as we arrive.
                        let drop = 280. * (1. - k);
                        use hearken::visuals::Shape::*;
                        match shape {
                            Rect { y, .. } | Circle { y, .. } | Label { y, .. } => *y += drop,
                            Line { from, to, .. } => {
                                from.1 += drop;
                                to.1 += drop;
                            }
                        }
                    }
                }
            }
            let water = if matches!(r.page, Approach | Landing) {
                r.target.coastal()
            } else {
                r.sea_leg()
            };
            if in_air || lift > 0. {
                if water {
                    ocean(s, t);
                } else {
                    hills(s, t);
                }
                if r.high && r.page == Flight {
                    for i in 0..36 {
                        let x = (i * 167 % 894 + 54) as f32;
                        let y = 361. + (i as f32 * 47. + t * 12.) % 175.;
                        s.circle(x, y, 38. + (i % 4) as f32 * 5., [155, 181, 206]);
                    }
                }
                if matches!(r.page, Approach | Landing) {
                    if water {
                        ferry(s, 89.);
                    }
                    let near = if r.page == Landing {
                        if reduced {
                            1.
                        } else {
                            crate::travel::ramp(r.elapsed, 0., crate::travel::CONTACT)
                        }
                    } else {
                        0.
                    };
                    quay(s, 0.52 + near * 0.48);
                    if near > 0. {
                        transit::markings(s, t, near);
                    }
                } else if !in_air {
                    quay(s, 1. - (lift * 1.4).min(1.));
                }
            }
            if (!in_air && lift == 0.) || (r.page == Lift && !reduced && f < 0.34) {
                let start = s.shapes.len();
                road(s, t, r.at, f, r.page == Lift && lift > 0.);
                if r.page == Lift {
                    let depth = (f / 0.34).powi(2);
                    for shape in &mut s.shapes[start..] {
                        recede(shape, depth);
                    }
                }
            }
            transit::landmark(s, r, f);
            if r.page == Flight {
                stops::flyby(s, r, f, reduced);
            }
            let rails = if reduced { [lift; 2] } else { r.runners() };
            let spring = if !reduced && r.page == Landing {
                let age = (t - crate::travel::CONTACT as f32).max(0.);
                14. * (20. * age).sin() * (-6. * age).exp()
            } else {
                0.
            };
            bike::santa(s, lift, t, rails, spring);
        }
    }
    if r.page == Runway {
        if let Some(site) = r.offered() {
            stops::itinerary(s, r, site);
        }
    }
    if matches!(r.page, Road | Approach | Landing | Runway) || (!reduced && r.exposed()) {
        match weather {
            Sky::Rain | Sky::Storm | Sky::Snow => {
                let drift = 22. * r.gust();
                for i in 0..96 {
                    let snow = weather == Sky::Snow;
                    let y = (i as f32 * 43. + t * if snow { 38. } else { 378. }) % 568. + 15.;
                    let x = (i as f32 * 137. + (y * 0.017).sin() * 14. + 985. - y * drift / 16.)
                        % 960.
                        + 20.;
                    if snow {
                        s.circle(x, y, 2. + (i % 3) as f32, IVORY);
                    } else {
                        s.line(
                            (x, y),
                            (x - 4. - drift * 0.75, y + 12.),
                            1.6,
                            [152, 196, 213],
                        );
                    }
                }
            }
            Sky::Cloud | Sky::Fog => {
                for i in 0..10 {
                    let x = (i as f32 * 313. + t * 2.8) % 785. + 110.;
                    let y = if weather == Sky::Fog { 212. } else { 57. } + (i * 53 % 92) as f32;
                    s.line((x - 90., y), (x + 90., y), 9., [188, 171, 185]);
                }
            }
            Sky::Clear => {}
        }
    }
    frame(s);
}
