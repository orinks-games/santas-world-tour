use super::*;
use Card::*;

fn flower(s: &mut Scene, x: f32, y: f32, k: f32, c: Color) {
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        s.circle(x + 10. * a.cos() * k, y + 10. * a.sin() * k, 9. * k, c)
    }
    s.circle(x, y, 6. * k, GOLD)
}
fn picnic(s: &mut Scene, v: &View) {
    let x = if v.set(0) == 1 || v.step() > 1 {
        406.
    } else {
        537.
    };
    s.rect(0., 497., 1000., 103., INK);
    for i in 0..12 {
        s.rect(i as f32 * 86., 497., 82., 103., OAK)
    }
    for pos in [268., 682.] {
        s.rect(pos, 233., 15., 319., HONEY);
        s.circle(pos + 8., 542., 23., INK);
        s.circle(pos + 8., 542., 11., GOLD);
    }
    for i in 0..30 {
        let u = i as f32 / 30.;
        s.rect(
            x + (204. - x) * u,
            171. + u * 120.,
            (764. - 204.) * u,
            5.,
            if i % 6 < 3 { RED } else { IVORY },
        );
    }
    if v.step() == 1 && v.set(1) == 0 {
        s.rect(278., 291., 409., 116., CRIMSON)
    } else if v.step() >= 1 {
        s.line((285., 299.), (680., 299.), 16., CRIMSON);
        for x in [319., 648.] {
            s.rect(x, 290., 5., 19., HONEY);
        }
    }
    if v.card == Some(Bench) {
        for i in 0..5 {
            knit(
                s,
                283. + 98. * i as f32,
                354.,
                1.23,
                [RED, TEAL, PURPLE][i % 3],
                [UMBER, PEACH][i % 2],
            )
        }
    }
    s.rect(213., 416., 539., 50., IVORY);
    for i in 0..10 {
        s.rect(213. + 55. * i as f32, 416., 26., 50., TEAL)
    }
    s.rect(213., 438., 539., 9., GREEN);
    for x in [314., 457., 595.] {
        oval(s, x, 411., 55., 8., IVORY);
        s.circle(x, 385., 31., GREEN);
        s.circle(x, 385., 26., IVORY);
        s.circle(x, 385., 22., RED);
        for j in 0..4 {
            s.circle(x - 14. + j as f32 * 9., 383. + (j % 2) as f32 * 8., 2., INK)
        }
    }
    for i in 0..6 {
        s.line(
            (1000., 360.),
            (870. + (i % 2) as f32 * 70., 172. + i as f32 * 51.),
            15.,
            GREEN,
        );
        flower(
            s,
            853. + (i % 2) as f32 * 80.,
            179. + i as f32 * 51.,
            1.4,
            RED,
        );
    }
    if v.card == Some(Breakfast) {
        for x in [768., 887.] {
            s.rect(x - 49., 443., 98., 57., ICE);
            s.rect(x - 51., 440., 103., 15., TEAL);
            star(s, x, 474., 12.)
        }
    }
    if v.step() == 0 {
        s.line((201., 468.), (102., 456.), 10., GOLD);
        let (x, y) = [(687., 488.), (139., 421.), (427., 143.)][v.at()];
        flag(s, x, y, v.t)
    }
}
fn kite(s: &mut Scene, v: &View) {
    s.rect(0., 304., 1000., 296., GREEN);
    oval(s, 484., 484., 412., 90., [64, 155, 118]);
    oval(s, 484., 484., 365., 70., [164, 190, 129]);
    s.rect(354., 468., 264., 30., HONEY);
    for x in [330., 649.] {
        for i in 0..3 {
            s.rect(x + 8. * i as f32, 431., 5., 50., IVORY)
        }
    }
    s.rect(491., 90., 6., 206., IVORY);
    s.rect(493., 90., 95., 38., [51, 123, 212]);
    for x in [672., 748., 827.] {
        s.rect(x, 305., 16., 191., OAK);
        s.circle(x, 305., 63., [36, 109, 87]);
        s.circle(x + 19., 315., 49., [54, 143, 92])
    }
    let x = 734. + 22. * (v.t * 0.46).sin();
    s.line((238., 456.), (x, 176.), 5., RED);
    s.line((x, 176.), (x + 43., 277.), 4., GOLD);
    for i in 0..4 {
        s.rect(x + i as f32 * 10., 198. + 22. * i as f32, 15., 11., IVORY)
    }
    for d in [-1., 1.] {
        for j in 0..23 {
            let u = j as f32 / 23.;
            s.rect(
                x - u * 63.,
                130. + d * u * 65.,
                126. * u,
                5.,
                if d < 0. { GOLD } else { CRIMSON },
            );
        }
    }
    s.line((x, 68.), (x, 203.), 4., IVORY);
    s.line((x - 61., 130.), (x + 61., 130.), 4., IVORY);
    // An envelope pegged to the string.
    let u = if v.card == Some(Tail) { 0.33 } else { 0.83 };
    let a = 238. + (x - 238.) * u;
    let y = 456. - 280. * u;
    s.rect(a - 43., y, 86., 55., IVORY);
    for d in [-1., 1.] {
        s.line((a + 42. * d, y), (a, y + 29.), 4., CRIMSON)
    }
    s.circle(a, y + 26., 6., RED);
    if v.step() == 1 {
        let i = v.at();
        flag(
            s,
            213. + 275. * (i % 3) as f32,
            [72., 253., 408.][i / 3],
            v.t,
        );
    } else if v.card == Some(Stars) {
        let mut last = (363., 88.);
        for (x, y) in [(395., 153.), (313., 152.), (471., 121.), (431., 226.)] {
            s.line(last, (x, y), 2., ICE);
            star(s, x, y, 16.);
            last = (x, y)
        }
    }
}
fn ferry(s: &mut Scene, x: f32, y: f32, k: f32, people: usize) {
    for i in 0..15 {
        let w = (142. - i as f32 * 2.8) * k;
        s.rect(
            x - w,
            y + i as f32 * 2.8 * k,
            2. * w,
            3.4 * k,
            if i < 4 { GOLD } else { GREEN },
        );
    }
    s.rect(x - 113. * k, y - 63. * k, 226. * k, 64. * k, IVORY);
    for j in 0..6 {
        s.rect(
            x + (-103. + 36. * j as f32) * k,
            y - 52. * k,
            27. * k,
            33. * k,
            if j == 1 || j == 3 { GOLD } else { INK },
        )
    }
    for j in 0..people {
        knit(
            s,
            x + 49. * (j as f32 - (people - 1) as f32 * 0.5) * k,
            y - 109. * k,
            k,
            [RED, TEAL, CRIMSON, PURPLE][j % 4],
            [UMBER, PEACH][j % 2],
        )
    }
    if people > 0 {
        for d in [-1., 1.] {
            s.line(
                (x + d * 9. * k, y - 72. * k),
                (x + d * 27. * k, y - 121. * k),
                12. * k,
                IVORY,
            )
        }
    }
    s.rect(x - 125. * k, y - 72. * k, 250. * k, 15. * k, HONEY);
    s.line(
        (x - 144. * k, y + 44. * k),
        (x + 141. * k, y + 44. * k),
        5. * k,
        ICE,
    );
}
fn choir(s: &mut Scene, v: &View) {
    if v.step() == 1 && v.pick(0) == Some(0) {
        for (i, n) in [2, 3, 0].into_iter().enumerate() {
            let x = 178. + 322. * i as f32;
            ferry(s, x, 434. + 4. * (v.t + i as f32).sin(), 1.01, n);
            if v.at() % 3 == i {
                flag(s, x, if v.at() < 3 { 264. } else { 406. }, v.t)
            }
        }
        return;
    }
    let returning = v.card == Some(Quay);
    let x = if returning { 577. } else { 683. };
    let y = if returning { 469. } else { 378. };
    ferry(
        s,
        x,
        y + 6. * (v.t * 1.4).sin(),
        if returning { 1.23 } else { 1.04 },
        if v.card == Some(Solo) { 5 } else { 3 },
    );
    s.rect(0., 463., 425., 105., OAK);
    s.rect(0., 465., 427., 14., HONEY);
    for i in 0..3 {
        if i != 2 || v.card != Some(Solo) {
            knit(
                s,
                76. + 122. * i as f32,
                370.,
                1.9,
                [TEAL, PURPLE, RED][i],
                [PEACH, UMBER, UMBER][i],
            );
        }
        s.rect(26. + i as f32 * 138., 480., 10., 89., HONEY);
    }
    if v.pick(0) == Some(1) || returning {
        for i in 0..3 {
            let y = if i == 1 { 151. } else { 211. };
            note(
                s,
                140. + i as f32 * 104.,
                y,
                if returning || i + 1 < v.step() {
                    GOLD
                } else {
                    ICE
                },
            );
        }
        if v.card.is_none() {
            for i in 0..3 {
                let x = 483. + 114. * i as f32;
                note(s, x, 545. - i as f32 * 28., IVORY);
                v.focus(s, i, x, 483. - i as f32 * 28.);
            }
        }
    }
    if v.card.is_some() {
        for i in 0..5 {
            note(
                s,
                544. + 66. * i as f32,
                170. + 21. * (v.t * 2. + i as f32).sin(),
                IVORY,
            )
        }
    }
}
fn train(s: &mut Scene, v: &View) {
    for i in 0..16 {
        s.rect(
            (i as f32 * 74. - v.t * 91.).rem_euclid(1140.) - 60.,
            501.,
            16.,
            70.,
            OAK,
        )
    }
    for y in [506., 550.] {
        s.rect(0., y, 1000., 10., ICE)
    }
    for i in 0..4 {
        let x = 135. + 243. * i as f32;
        for dx in [-76., 76.] {
            s.circle(x + dx, 477., 30., INK);
            s.circle(x + dx, 477., 17., HONEY)
        }
        s.rect(x - 114., 263., 228., 211., IVORY);
        s.rect(x - 114., 416., 228., 36., CRIMSON);
        s.rect(x - 101., 286., 202., 115., INK);
        knit(s, x, 340., 1.21, [RED, GREEN, PURPLE, TEAL][i], PEACH);
        match i {
            0 => {
                for j in 0..3 {
                    peak(s, x - 17. + j as f32 * 17., 288., 12., 36., GOLD)
                }
            }
            1 => {
                s.line((x + 49., 331.), (x + 49., 396.), 5., IVORY);
                peak(s, x + 49., 307., 31., 52., RED);
            }
            2 => star(s, x + 23., 378., 12.),
            _ => s.rect(x - 34., 373., 69., 25., ICE),
        }
        if v.step() < 2 {
            v.focus(s, i, x, 230.)
        }
        if v.card == Some(Platform) || v.card == Some(Salute) && i == 2 {
            let x = x - 54.;
            let y = 360. + 11. * (v.t * 3. + i as f32).sin();
            s.circle(x, y, 14., IVORY);
            for j in 0..4 {
                s.line(
                    (x - 12. + j as f32 * 7., y),
                    (x - 16. + j as f32 * 9., y - 24.),
                    6.,
                    IVORY,
                )
            }
        }
    }
    if v.card.is_none() {
        box_tied(s, 491., 564., 1.18, TEAL)
    }
}
fn kitchen(s: &mut Scene, v: &View) {
    table(s, 444.);
    for x in [95., 910.] {
        super::super::cards::parol(s, x, 350., true);
    }
    let level = v.step() > 1 || v.step() == 1 && v.set(0) == 2;
    let y = if level { 399. } else { 351. };
    s.line((193., 399.), (815., y), 19., HONEY);
    peak(s, 500., 366., 63., 78., GOLD);
    for i in 0..4 {
        let x = 258. + 116. * (i % 2) as f32;
        let y = 317. + i as f32 / 2. - (i / 2) as f32 * 71.;
        s.rect(x - 52., y, 104., 66., IVORY);
        s.rect(x - 56., y - 5., 112., 19., RED);
        s.circle(x, y + 37., 19., GOLD);
        star(s, x, y + 37., 9.);
    }
    let n = if v.step() != 1 {
        2
    } else {
        [1, 0, 2][v.set(0)]
    };
    for i in 0..n {
        let x = 620. + 132. * i as f32;
        s.rect(x - 53., y - 101., 106., 87., ICE);
        if v.step() == 1 && v.set(1) == 0 {
            s.rect(x + 45., y - 119., 19., 111., GREEN)
        } else {
            s.rect(x - 61., y - 114., 122., 21., GREEN);
            s.circle(x, y - 121., 12., GREEN)
        }
        s.rect(x - 53., y - 63., 106., 17., TEAL)
    }
    if v.card.is_some() {
        for i in 0..6 {
            let x = 168. + 135. * i as f32;
            oval(s, x, 503., 52., 19., IVORY);
            oval(s, x, 501., 44., 15., HONEY);
            s.line((x, 500.), (x + 28., 460.), 6., ICE);
        }
        if v.card == Some(Trolley) {
            for x in [142., 851.] {
                s.circle(x, 554., 29., INK);
                s.circle(x, 554., 15., GOLD)
            }
        }
    }
}

fn fish(s: &mut Scene, x: f32, y: f32, k: f32, c: Color) {
    for i in 0..16 {
        let w = i as f32 * 1.9 * k;
        s.rect(x - 52. * k - i as f32 * 2. * k, y - w, 2.6 * k, 2. * w, c)
    }
    peak(s, x - 10. * k, y - 44. * k, 28. * k, 26. * k, c);
    oval(s, x, y, 65. * k, 29. * k, c);
    for j in 0..5 {
        s.circle(x + (9. - 14. * j as f32) * k, y, 4. * k, IVORY)
    }
    s.circle(x + 39. * k, y - 5. * k, 7. * k, INK)
}
fn flotilla(s: &mut Scene, v: &View) {
    if v.step() == 0 {
        for i in 0..6 {
            let x = 182. + 320. * (i % 3) as f32;
            let y = 317. + 183. * (i / 3) as f32 + 6. * (v.t * 1.6 + i as f32).sin();
            ferry(s, x, y, 0.83, 0);
            if i == 0 || i == 2 {
                for d in [-1., 1.] {
                    s.line((x + 18. * d, y - 61.), (x + 51. * d, y - 105.), 7., GOLD);
                    s.line((x + 34. * d, y - 81.), (x + 32. * d, y - 116.), 6., GOLD);
                    s.line((x + 41. * d, y - 93.), (x + 66. * d, y - 97.), 5., GOLD);
                }
            } else if i == 4 {
                for d in [-1., 1.] {
                    fir(s, x + d * 30., y - 57., 0.54)
                }
            } else if i == 3 {
                for j in 0..3 {
                    star(s, x - 42. + j as f32 * 42., y - 90., 13.)
                }
            } else {
                s.line((x, y - 60.), (x, y - 124.), 5., IVORY);
                s.line((x, y - 124.), (x + 41., y - 124.), 5., IVORY);
                s.circle(x + 41., y - 115., 10., GOLD);
                s.circle(x + 41., y - 115., 6., INK)
            }
            v.focus(s, i, x, y - 135.);
        }
    } else {
        let y = 441. + 5. * (v.t * 2.).sin();
        ferry(s, 498., y, 1.81, 0);
        s.line((322., y - 113.), (322., y - 320.), 9., IVORY);
        s.line((322., y - 320.), (504., y - 320.), 9., IVORY);
        s.line((504., y - 320.), (504., y - 264.), 5., GOLD);
        fish(s, 501., y - 218., 1.9, RED);
        if v.step() == 1 {
            for (i, x) in [357., 616., 502.].into_iter().enumerate() {
                s.circle(x, y - 276., 12., GOLD);
                s.circle(x, y - 276., 7., INK);
                v.focus(s, i, x, y - 307.)
            }
        }
        if v.card == Some(Shimmer) {
            fish(s, 510., 548., 0.86, ICE)
        }
        if v.card == Some(Salmon) {
            for j in 0..5 {
                star(
                    s,
                    743. + 37. * j as f32,
                    377. - 21. * j as f32,
                    8. + j as f32 * 2.,
                )
            }
        }
    }
}
fn line_end(s: &mut Scene, v: &View) {
    let dx = if v.card.is_some() { 46. } else { 0. };
    s.rect(0., 490., 1000., 110., INK);
    for x in [317., 702.] {
        s.circle(dx + x, 499., 53., INK);
        s.circle(dx + x, 499., 32., IVORY);
        s.circle(dx + x, 499., 21., HONEY);
    }
    s.rect(170. + dx, 217., 666., 263., TEAL);
    s.rect(170. + dx, 447., 666., 26., GREEN);
    s.rect(170. + dx, 217., 666., 34., IVORY);
    for i in 0..5 {
        let x = 252. + 124. * i as f32 + dx;
        s.rect(x - 54., 270., 108., 107., INK);
        if i == 4 || v.card == Some(Passengers) {
            knit(
                s,
                x,
                319.,
                1.1,
                [TEAL, RED, GREEN][i % 3],
                [UMBER, PEACH][i % 2],
            )
        }
        if v.card == Some(Ribbon) && i < 4 {
            box_tied(s, x, 368., 0.82, RED)
        }
    }
    for j in 0..23 {
        let u = j as f32 / 22.;
        let c = if j < 8 {
            IVORY
        } else if j < 16 {
            [168, 104, 203]
        } else {
            RED
        };
        if j < v.step() * 8 {
            flower(
                s,
                290. + dx + u * 444.,
                387. + 54. * (u * std::f32::consts::PI).sin(),
                0.83,
                c,
            )
        }
    }
    if v.card.is_none() {
        for (i, c) in [RED, IVORY, [168, 104, 203]].into_iter().enumerate() {
            flower(s, 298. + 209. * i as f32, 533., 1.7, c);
        }
    }
    s.circle(802. + dx, 414., 18., GOLD);
    s.circle(802. + dx, 414., 10., IVORY);
}
pub(super) fn paint(s: &mut Scene, v: &View) {
    match v.city {
        Auckland => picnic(s, v),
        Wellington => kite(s, v),
        Sydney => choir(s, v),
        Tokyo => train(s, v),
        Manila => kitchen(s, v),
        Vancouver => flotilla(s, v),
        Honolulu => line_end(s, v),
        _ => unreachable!(),
    }
    if v.city != Wellington {
        bulbs(s, (17., 23.), (982., 23.), 44., 1.1)
    }
}
