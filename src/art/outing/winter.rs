use super::*;
use Card::*;

fn cat(s: &mut Scene, x: f32, y: f32, dark: bool) {
    let c = if dark { INK } else { [127, 143, 172] };
    for d in [-1., 1.] {
        peak(s, x + 31. * d, y - 67., 17., 36., c);
        peak(s, x + 31. * d, y - 56., 11., 27., PEACH);
    }
    s.circle(x, y - 13., 46., c);
    for d in [-1., 1.] {
        s.circle(x + 17. * d, y - 19., 8., GOLD);
        s.line((x + 17. * d, y - 25.), (x + 17. * d, y - 13.), 4., INK);
        for j in [-1., 0., 1.] {
            s.line((x + d * 27., y), (x + d * 62., y + 12. * j), 2., IVORY)
        }
    }
    s.circle(x, y - 4., 5., PEACH)
}
fn arcade(s: &mut Scene, v: &View) {
    table(s, 476.);
    let first = v.pick(0).unwrap_or(0);
    for i in 0..3 {
        let x = 180. + i as f32 * 320.;
        for (r, c) in [
            (142., INK),
            (133., HONEY),
            (120., if i == 1 { CRIMSON } else { OAK }),
        ] {
            s.circle(x, 322., r, c);
            s.rect(x - r, 322., r * 2., 162., c)
        }
        if i == 1 {
            for j in 0..2 {
                let x = x - 56. + j as f32 * 112.;
                s.rect(x - 48., 357., 96., 111., GOLD);
                peak(s, x, 286., 56., 73., GREEN);
                s.circle(x, 414., 42., OAK);
                if v.step() >= 2 && j == 0 || v.step() >= 4 {
                    let black = match v.card {
                        Some(Dictionary) => j == 0,
                        Some(Hat) => j == 1,
                        _ => (j == 0) == (first == 0),
                    };
                    cat(s, x, 419., black)
                }
            }
        } else {
            if i == 0 {
                for n in 0..6 {
                    s.rect(
                        x - 86. + 30. * n as f32,
                        375. - (n % 2) as f32 * 31.,
                        24.,
                        92. + (n % 2) as f32 * 31.,
                        [TEAL, GOLD, CRIMSON][n % 3],
                    )
                }
            } else {
                s.rect(x - 53., 390., 106., 73., TEAL);
                s.rect(x - 83., 456., 166., 11., GREEN);
                s.rect(x - 54., 428., 108., 15., RED)
            }
            if v.step() == 0 || v.step() < 3 && usize::from(first) != i {
                cat(s, x, 342., i == 0)
            }
        }
        v.focus(s, i, x, 165.)
    }
    if v.step() == 1 || v.step() == 3 {
        let x = 180. + 320. * v.at() as f32;
        cat(s, x, 499., (v.step() == 1) == (first == 0));
        for j in 0..6 {
            s.rect(
                x - 86.,
                502. + j as f32 * 12.,
                172.,
                12.,
                if j % 2 == 1 { GOLD } else { HONEY },
            )
        }
    }
    if v.card == Some(Hat) {
        s.rect(422., 466., 156., 55., TEAL);
        s.rect(396., 517., 208., 16., GOLD)
    }
    if v.card == Some(Dictionary) {
        s.rect(422., 466., 156., 55., CRIMSON);
        s.rect(437., 480., 126., 32., IVORY)
    }
}
fn stall(s: &mut Scene, v: &View) {
    let wood = [103, 46, 51];
    table(s, 458.);
    s.rect(104., 114., 792., 344., wood);
    s.rect(130., 142., 740., 293., INK);
    for i in 0..12 {
        let x = 104. + i as f32 * 66.;
        let c = if i % 2 == 0 { RED } else { IVORY };
        s.rect(x, 86., 66., 60., c);
        s.circle(x + 33., 145., 33., c);
    }
    for i in 0..6 {
        let x = 193. + 120. * i as f32;
        let y = 365. - (i % 3) as f32 * 27.;
        s.rect(x - 52., y, 104., 434. - y, [GREEN, CRIMSON, OAK][i % 3]);
        s.rect(x + 24., y - 53., 14., 47., OAK);
        peak(s, x, y - 61., 63., 63., IVORY);
        for dx in [-21., 21.] {
            s.rect(x + dx - 10., y + 9., 21., 23., GOLD)
        }
    }
    let count = if v.card.is_some() {
        88
    } else if v.step() > 0 {
        27
    } else {
        0
    };
    for j in 0..count {
        let x = 148. + (j * 107 % 696) as f32;
        let y = 179. + (j as f32 * 31. + v.t * 34.) % 235.;
        s.rect(x, y, 6., 7., IVORY);
    }
    if v.card == Some(Dancers) {
        for x in [441., 559.] {
            let x = x + 9. * (v.t * 1.3).sin();
            knit(s, x, 361., 1.37, RED, PEACH)
        }
        note(s, 509., 282., GOLD)
    }
    if v.step() == 0 {
        for i in 0..3 {
            let x = 222. + 275. * i as f32;
            if i == 2 {
                for d in [-1., 1.] {
                    s.line((x, 463.), (x + d * 88., 524.), 8., GOLD)
                }
                s.line((x - 88., 524.), (x + 88., 524.), 8., GOLD)
            } else {
                s.rect(x - 75., 460., 150., 74., if i == 1 { ICE } else { HONEY });
                s.rect(x - 84., 456., 168., 20., GOLD);
                if i == 1 {
                    for j in 0..14 {
                        s.circle(
                            x - 61. + (j % 7) as f32 * 20.,
                            491. + (j / 7) as f32 * 27.,
                            5.,
                            INK,
                        )
                    }
                }
            }
            v.focus(s, i, x, 439.);
        }
    } else {
        let x = 189.;
        s.circle(x, 464., 85., INK);
        s.circle(x, 464., 63., ICE);
        for j in 0..10 {
            let a = j as f32 * TAU / 10. + v.t * 1.8;
            s.line(
                (x, 464.),
                (x + 62. * a.cos(), 464. + 62. * a.sin()),
                6.,
                SLATE,
            );
        }
        s.circle(x, 464., 16., GOLD);
        let y = if v.step() > 1 || v.set(0) == 1 {
            206.
        } else {
            312.
        };
        for x in [159., 219.] {
            s.line((x, 466.), (x, y), 6., CRIMSON)
        }
        s.circle(x, y, 34., HONEY);
        s.circle(x, y, 17., INK)
    }
}
const SLATE: Color = [60, 77, 111];
fn boot(s: &mut Scene, x: f32, y: f32, k: f32, c: Color) {
    s.rect(x - 49. * k, y - 131. * k, 69. * k, 127. * k, c);
    s.circle(x + 43. * k, y - 32. * k, 32. * k, c);
    s.rect(x - 49. * k, y - 57. * k, 94. * k, 54. * k, c);
    s.rect(x - 58. * k, y - 136. * k, 87. * k, 27. * k, IVORY);
    for j in 0..3 {
        s.rect(
            x - 10. * k,
            y - (105. - j as f32 * 18.) * k,
            36. * k,
            7. * k,
            GOLD,
        )
    }
    s.rect(x - 51. * k, y - 11. * k, 134. * k, 15. * k, INK);
}
fn sill(s: &mut Scene, v: &View) {
    if v.step() < 2 {
        for i in 0..6 {
            let x = 218. + (i % 3) as f32 * 280.;
            let y = 281. + (i / 3) as f32 * 206.;
            s.rect(x - 119., y - 116., 238., 188., HONEY);
            s.rect(
                x - 107.,
                y - 104.,
                214.,
                164.,
                if i < 3 { PURPLE } else { GREEN },
            );
            if v.step() == 0 {
                if i < 3 {
                    if i == 1 {
                        s.circle(x, y - 47., 28., GOLD);
                        s.circle(x + 15., y - 56., 25., PURPLE)
                    } else {
                        star(s, x, y - 49., 26.)
                    }
                    for j in 0..if i == 0 { 1 } else { 2 } {
                        s.rect(x - 21. + j as f32 * 28., y + 4., 17., 31., GOLD)
                    }
                    v.focus(s, i, x, y - 137.)
                } else {
                    boot(s, x, y + 27., 0.66, CRIMSON)
                }
            } else {
                match i {
                    1 => {
                        for d in [-1., 1.] {
                            boot(s, x + d * 55., y + 36., 0.62, TEAL)
                        }
                    }
                    4 => {
                        oval(s, x, y - 13., 85., 50., GOLD);
                        for j in 0..3 {
                            s.line(
                                (x - 42. + j as f32 * 35., y - 33.),
                                (x - 33. + j as f32 * 35., y - 5.),
                                7.,
                                HONEY,
                            );
                        }
                    }
                    5 => {
                        for j in 0..3 {
                            s.circle(x - 52. + j as f32 * 52., y - 22., 27., RED)
                        }
                    }
                    2 => {
                        oval(s, x, y, 61., 28., HONEY);
                        s.circle(x + 45., y - 25., 33., HONEY);
                        s.circle(x + 69., y - 20., 9., INK)
                    }
                    _ => {
                        s.circle(x, y - 33., 41., TEAL);
                        s.rect(x - 33., y - 22., 66., 53., TEAL)
                    }
                }
                v.focus(s, i, x, y - 128.);
            }
        }
    } else {
        table(s, 444.);
        for j in 0..6 {
            s.rect(72. + 143. * j as f32, 424., 137., 34., IVORY)
        }
        let left = if v.step() > 2 { 0 } else { [1, 0, 2][v.set(0)] };
        let right = if v.step() > 2 { 5 } else { [4, 3, 5][v.set(1)] };
        boot(s, 460., 417., 1.9, CRIMSON);
        for i in [left, right] {
            boot(s, 130. + 143. * i as f32, 426., 0.86, TEAL)
        }
        if v.card == Some(Sketch) {
            super::super::cards::envelope(s)
        }
        if v.card == Some(Socks) {
            for x in [406., 478.] {
                boot(s, x, 175., 0.56, GREEN)
            }
        }
    }
}
fn party(s: &mut Scene, v: &View) {
    s.rect(285., 154., 430., 446., OAK);
    s.rect(279., 152., 443., 13., IVORY);
    s.rect(348., 37., 102., 77., HONEY);
    peak(s, 399., 15., 61., 32., INK);
    for d in [-1., 1.] {
        s.line((400. + d * 32., 110.), (400. + d * 43., 151.), 9., INK)
    }
    let floor = |passenger: u8| {
        if v.card.is_some() || (v.step() == 3 && v.pick(1) == Some(passenger)) {
            Some(0)
        } else if v.step() == 2 && v.pick(1) == Some(passenger) {
            None
        } else {
            Some(usize::from(passenger))
        }
    };
    for i in 0..4 {
        let y = 140. + i as f32 * 136.;
        if i > 0 {
            s.rect(361., y - 92., 277., 98., INK);
            s.rect(350., y, 299., 13., IVORY);
            for x in [296., 657.] {
                s.rect(x, y - 88., 43., 79., GOLD);
                s.rect(x, y - 51., 43., 8., OAK)
            }
        }
        if floor(1) == Some(i) {
            knit(s, 479., y - 52., 0.97, TEAL, PEACH);
            for n in 0..10 {
                s.rect(458. + 12. * n as f32, y - 23., 10., 25., IVORY);
                if n % 3 != 0 {
                    s.rect(465. + 12. * n as f32, y - 24., 7., 14., INK)
                }
            }
        }
        if floor(2) == Some(i) {
            knit(s, 592., y - 52., 0.94, RED, UMBER);
            s.rect(618., y - 45., 54., 44., ICE);
            s.rect(612., y - 49., 66., 10., GREEN)
        }
        if v.card.is_none() && i == v.at() {
            s.rect(99., y - 10., 171., 16., GOLD);
            if v.step() == 2 {
                knit(
                    s,
                    142.,
                    y - 63.,
                    0.8,
                    if v.pick(1) == Some(1) { TEAL } else { RED },
                    PEACH,
                )
            }
            s.line((135., y - 11.), (185., y - 35.), 12., RED);
            s.line((185., y - 35.), (227., y - 11.), 12., RED);
            s.line((222., y - 12.), (203., y - 71.), 7., ICE);
            s.line((190., y - 71.), (219., y - 71.), 7., INK);
            s.line((185., y - 56.), (185., y - 18.), 9., RED);
            s.circle(182., y - 62., 16., IVORY);
            s.rect(168., y - 75., 29., 14., RED);
            s.line((185., y - 44.), (146., y - 32.), 9., RED);
            for x in [131., 230.] {
                s.circle(x, y - 9., 21., INK);
                s.circle(x, y - 9., 11., ICE)
            }
            flag(s, 186., y - 79., v.t);
        }
    }
    if v.card.is_some() {
        for i in 0..5 {
            note(
                s,
                135. + i as f32 * 37.,
                274. + 55. * (i as f32).sin(),
                GOLD,
            )
        }
        if v.card == Some(Soup) {
            oval(s, 521., 506., 92., 37., IVORY);
            oval(s, 521., 505., 76., 29., HONEY)
        } else {
            knit(s, 529., 483., 1.32, CRIMSON, UMBER)
        }
    }
    fir(s, 846., 550., 1.39)
}
fn rink(s: &mut Scene, v: &View) {
    oval(s, 500., 404., 469., 166., IVORY);
    oval(s, 500., 401., 446., 148., ICE);
    fir(s, 86., 326., 1.2);
    fir(s, 920., 331., 1.4);
    for j in 0..14 {
        let x = 134. + (j * 199 % 589) as f32;
        s.line(
            (x, 425. + (j * 17 % 86) as f32),
            (x + 135., 347. + (j * 13 % 86) as f32),
            3.,
            [102, 185, 209],
        );
    }
    let xy = |i: usize| (240. + 260. * (i % 3) as f32, 317. + 174. * (i / 3) as f32);
    let pennant = v.card == Some(Pennant) || v.pick(0) == Some(0) || v.step() == 0 && v.at() == 0;
    let path = crate::adventure::trace(pennant);
    let length = if v.card.is_some() || v.step() == 0 {
        path.len()
    } else {
        v.step()
    };
    for seg in path[..length].windows(2) {
        let (p, q) = (xy(seg[0] as usize), xy(seg[1] as usize));
        s.line(p, q, 15., TEAL);
        s.line(p, q, 9., IVORY);
    }
    for i in 0..6 {
        let (x, y) = xy(i);
        s.circle(x, y, 18., INK);
        s.circle(x, y, 11., GOLD);
        if v.step() > 0 {
            v.focus(s, i, x, y - 32.)
        }
    }
    if v.card == Some(Frame) {
        s.circle(500., 406., 54., IVORY)
    } else if v.card == Some(Pennant) {
        s.rect(498., 172., 7., 138., HONEY);
        s.rect(505., 172., 90., 58., IVORY)
    }
}
pub(super) fn paint(s: &mut Scene, v: &View) {
    match v.city {
        Istanbul => arcade(s, v),
        Vienna => stall(s, v),
        Reykjavik => sill(s, v),
        NewYork => party(s, v),
        Montreal => rink(s, v),
        _ => unreachable!(),
    }
    if v.city != NewYork {
        bulbs(s, (8., 30.), (991., 30.), 39., 0.89)
    }
}
