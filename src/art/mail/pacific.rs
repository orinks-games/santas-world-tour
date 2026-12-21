use super::*;

fn fantail(s: &mut Scene, x: f32, y: f32) {
    // Fan of dark, white-tipped feathers and a broad pale eyebrow.
    for j in 0..7 {
        let angle = -1.34 + j as f32 * 0.31;
        let tip = (x + 28. + 77. * angle.cos(), y - 6. + 77. * angle.sin());
        s.line((x + 22., y + 1.), tip, 19., INK);
        s.circle(tip.0, tip.1, 8., PAPER);
    }
    oval(s, x, y, 42., 29., WOOD);
    oval(s, x - 9., y + 9., 29., 17., HONEY);
    s.line((x - 22., y - 18.), (x - 63., y - 19.), 9., GOLD);
    s.circle(x - 27., y - 17., 26., INK);
    s.circle(x - 33., y - 18., 5., IVORY);
    s.line((x - 45., y - 27.), (x - 11., y - 33.), 6., IVORY);
    s.line((x + 1., y - 5.), (x + 36., y + 1.), 8., IVORY);
    for dx in [-11., 14.] {
        s.line((x + dx, y + 20.), (x + dx - 5., y + 36.), 6., INK);
    }
}

pub(super) fn cart(s: &mut Scene, i: usize, fitted: bool, stamp: Option<Stamp>) {
    let done = stamp.is_some();
    for x in [126., 196., 804., 874.] {
        s.rect(x - 10., 272., 20., 217., [42, 116, 160]);
        s.circle(x, 272., 12., TEAL);
        s.circle(x, 254., 8., RED);
    }
    for x in [95., 674.] {
        for y in [304., 402.] {
            s.rect(x, y, 231., 15., [51, 136, 167]);
        }
    }
    oval(s, 493., 506., 300., 17., INK);
    for x in [339., 584.] {
        s.circle(x, 420., 39., INK)
    }
    for k in 0..3 {
        let x = 368. + k as f32 * 90.;
        mail(s, x, 294. - (k % 2) as f32 * 24., 1.35);
    }
    s.line((623., 394.), (841., 455.), 18., GOLD);
    s.circle(842., 456., 21., RED);
    s.rect(285., 305., 369., 141., INK);
    s.rect(293., 309., 353., 129., CRIMSON);
    s.rect(297., 326., 345., 87., RED);
    s.rect(267., 295., 404., 18., GOLD);
    for x in [316., 619.] {
        star(s, x, 368., 17.);
    }
    mail(s, 464., 373., 1.2);
    wheel(s, 361., 451., 55.);
    if fitted || done {
        wheel(s, 571., 451., 55.);
        if stamp == Some(Stamp::Fantail) || (!done && i == 1) {
            if done {
                for x in [475., 515., 555.] {
                    mail(s, x, 203., 0.72);
                }
            }
            fantail(s, 447., 255.);
        } else {
            if done {
                s.rect(382., 127., 109., 76., IVORY);
                s.line((398., 175.), (426., 150.), 6., TEAL);
                s.line((426., 150.), (452., 175.), 6., TEAL);
                s.rect(413., 172., 27., 18., RED);
                star(s, 467., 149., 10.);
            }
            cards::horse(s, 459., 251., PAPER);
            if done {
                s.line((484., 207.), (445., 194.), 8., GOLD);
                s.circle(445., 194., 5., RED);
            }
        }
    } else {
        disc(s, 571., 451., 25., GOLD);
        s.circle(571., 451., 16., INK);
        s.rect(551., 441., 10., 20., GOLD);
        wheel(s, 778., 430., 82.);
        s.circle(778., 430., 40., GOLD);
        if i == 2 {
            s.rect(753., 405., 50., 50., INK)
        } else {
            s.circle(778., 430., 28., INK);
            if i == 1 {
                s.rect(746., 405., 17., 50., GOLD);
            }
        }
        star(s, 839., 371., 15.);
    }
}

fn uke(s: &mut Scene, x: f32, y: f32) {
    s.line((x, y), (x + 50., y - 76.), 16., WOOD);
    s.line((x + 48., y - 74.), (x + 65., y - 98.), 21., HONEY);
    s.circle(x + 17., y - 26., 28., HONEY);
    s.circle(x - 6., y + 6., 36., HONEY);
    s.circle(x + 3., y - 5., 14., INK);
    for dx in [-4., 4.] {
        s.line((x - 11. + dx, y + 13.), (x + 64. + dx, y - 97.), 2., IVORY)
    }
}

pub(super) fn duet(s: &mut Scene, i: usize, lead: Option<u8>, stamp: Option<Stamp>) {
    s.line((20., 499.), (979., 326.), 21., INK);
    s.line((20., 493.), (979., 320.), 5., GOLD);
    cards::carriage(s, 144., 414., false);
    s.circle(273., 263., 31., TEAL);
    s.rect(233., 273., 80., 13., IVORY);
    s.circle(272., 226., 10., GOLD);
    let done = stamp.is_some();
    let first = stamp.map_or(lead, |p| Some(if p == Stamp::Strum { 2 } else { 0 }));
    for j in 0..3 {
        let x = 535. + 166. * j as f32;
        let selected = first == Some(j as u8);
        let y = if selected { 302. } else { 402. };
        disc(
            s,
            x,
            y,
            76.,
            if selected {
                GOLD
            } else if !done && i == j {
                IVORY
            } else {
                [79, 81, 113]
            },
        );
        s.circle(x, y, 66., INK);
        for k in 0..3 {
            s.circle(x, y, 56. - k as f32 * 7., NIGHT);
            s.circle(x, y, 54. - k as f32 * 7., INK);
        }
        if j == 2 {
            uke(s, x - 16., y + 31.)
        } else if j == 1 {
            for d in [-22., 0., 22.] {
                s.line((x - 42., y + d), (x + 25., y + d), 6., TEAL);
                s.circle(x + 28., y + d - 6., 9., TEAL);
                s.circle(x + 28., y + d - 6., 4., INK);
            }
        } else {
            note(s, x - 14., y + 18., GOLD);
            note(s, x + 16., y + 11., IVORY);
        }
        if selected {
            star(s, x, y - 107., 17.);
        }
        if done && j != 1 {
            note(s, x + 42., y - 81., if selected { GOLD } else { TEAL })
        }
    }
}

pub(super) fn counter(s: &mut Scene, i: usize, sent: u8, parcel: Option<u8>, done: bool) {
    super::super::ferry(s, 83.);
    for k in 0..3 {
        let x = 389. + 215. * k as f32;
        let returned = done || sent & (1 << k) != 0;
        let active = parcel.map_or(i == k, |p| usize::from(p) == k);
        let y = if active && !returned { 314. } else { 386. };
        if returned {
            oval(s, x, 468., 90., 16., IVORY);
            s.rect(x - 58., 411., 116., 55., HONEY);
            oval(s, x, 416., 60., 14., IVORY);
            for dx in [-25., 0., 25.] {
                s.circle(x + dx, 400., 13., RED)
            }
            star(s, x, 351., 16.);
            continue;
        }
        disc(s, x, y, 91., if active { GOLD } else { HONEY });
        s.circle(x, y, 79., if active { IVORY } else { PAPER });
        match k {
            0 => {
                s.line((x - 39., y - 20.), (x + 39., y - 20.), 29., TEAL);
                disc(s, x - 21., y, 29., TEAL);
                s.circle(x - 21., y, 12., INK);
                s.line((x + 37., y - 17.), (x + 49., y + 47.), 7., WOOD);
            }
            1 => {
                for j in 0..5 {
                    s.rect(x - 52., y - 27. + j as f32 * 13., 104., 2., HONEY)
                }
                note(s, x - 30., y + 18., CRIMSON);
                note(s, x + 7., y + 5., INK);
            }
            _ => {
                s.circle(x, y, 47., RED);
                for dx in [-20., 0., 20.] {
                    s.line(
                        (x - 20. + dx, y - 21.),
                        (x + 20. + dx, y + 21.),
                        6.,
                        CRIMSON,
                    );
                }
                s.line((x - 25., y + 22.), (x + 38., y - 55.), 6., GOLD);
                s.circle(x + 38., y - 55., 9., WOOD);
            }
        }
    }
    if done {
        for j in 0..28 {
            let x = 125. + 27. * j as f32;
            s.rect(
                x,
                511. + (j as f32 * 0.37).sin() * 11.,
                27.,
                39.,
                if j % 2 == 0 { TEAL } else { IVORY },
            );
        }
    } else if parcel.is_some() {
        // The three groups have their own coloured baggage tickets.
        for j in 0..3 {
            s.rect(
                322. + j as f32 * 215.,
                508.,
                133.,
                49.,
                if j == i { IVORY } else { HONEY },
            );
            for k in 0..=j {
                s.circle(362. + j as f32 * 215. + k as f32 * 24., 532., 7., INK)
            }
        }
    }
}

pub(super) fn rail(s: &mut Scene, i: usize, cars: [u8; 3], done: bool) {
    for n in 0..28 {
        s.rect(27. + n as f32 * 35., 489., 21., 24., INK)
    }
    s.rect(17., 480., 966., 10., GOLD);
    s.rect(71., 327., 125., 110., RED);
    s.rect(108., 253., 112., 184., CRIMSON);
    s.rect(101., 240., 126., 15., GOLD);
    s.rect(129., 271., 65., 59., IVORY);
    s.rect(49., 273., 42., 123., FIR);
    s.rect(39., 273., 64., 24., GOLD);
    for k in 0..4 {
        s.circle(
            66. + k as f32 * 22.,
            247. - k as f32 * 33.,
            11. + k as f32 * 4.,
            PAPER,
        )
    }
    s.rect(79., 430., 843., 15., INK);
    for x in [96., 183.] {
        wheel(s, x, 451., 28.);
    }
    for (j, c) in (if done { [0, 1, 2] } else { cars })
        .into_iter()
        .enumerate()
    {
        let x = 350. + j as f32 * 239.;
        let trim = if !done && i < 2 && (j == i || j == i + 1) {
            IVORY
        } else {
            GOLD
        };
        for dx in [-56., 56.] {
            wheel(s, x + dx, 451., 28.)
        }
        match c {
            0 => {
                if done {
                    for n in 0..6 {
                        s.line((x, 291.), (x + 40. + n as f32 * 26., 378.), 18., GOLD)
                    }
                }
                s.rect(x - 8., 269., 16., 140., GOLD);
                peak(s, x, 202., 79., 110., TEAL);
                s.rect(x - 73., 301., 146., 13., IVORY);
                s.circle(x, 219., 17., GOLD);
            }
            1 => {
                for n in 0..5 {
                    let bx = x - 82. + 33. * n as f32;
                    let h = 94. + ((n * 41) % 77) as f32;
                    s.rect(bx, 384. - h, 31., h, [CRIMSON, TEAL, RED, FIR, HONEY][n]);
                    s.rect(bx, 404. - h, 31., 5., IVORY);
                    s.rect(bx, 347., 31., 5., GOLD);
                }
            }
            _ => {
                s.rect(x - 78., 304., 156., 84., HONEY);
                s.rect(x - 78., 338., 156., 12., IVORY);
                oval(s, x, 307., 82., 25., IVORY);
                for d in [-39., 0., 39.] {
                    s.circle(x + d, 291., 18., RED);
                    s.circle(x + d - 4., 275., 6., FIR);
                }
            }
        }
        s.rect(x - 100., 371., 200., 65., INK);
        s.rect(
            x - 94.,
            376.,
            188.,
            54.,
            if j % 2 == 0 { CRIMSON } else { FIR },
        );
        s.rect(x - 99., 370., 198., 12., trim);
        star(s, x, 404., 13.);
        if !done && i == j && i < 2 {
            let at = x + 118.;
            s.line((at - 55., 189.), (at + 55., 189.), 6., GOLD);
            for d in [-1., 1.] {
                for t in [-1., 1.] {
                    s.line(
                        (at + 35. * d, 189. + t * 15.),
                        (at + 56. * d, 189.),
                        6.,
                        IVORY,
                    );
                }
            }
        }
    }
    if !done && i == 2 {
        star(s, 160., 301., 14.)
    }
}

fn cutout(s: &mut Scene, x: f32, y: f32, k: usize, c: Color) {
    match k {
        0 => {
            for n in 0..5 {
                let point = |j: usize| {
                    let a = j as f32 * TAU / 5.;
                    (x + 24. * a.sin(), y - 24. * a.cos())
                };
                s.line(point(n), point(n + 2), 5., c);
            }
        }
        1 => {
            s.line((x - 22., y + 8.), (x + 22., y + 8.), 9., c);
            s.rect(x - 16., y + 10., 32., 8., c);
            peak(s, x - 2., y - 24., 14., 26., c);
        }
        2 => {
            oval(s, x - 4., y, 19., 12., c);
            for d in [-1., 1.] {
                s.line((x + 8., y), (x + 23., y + 10. * d), 8., c)
            }
            s.circle(x - 13., y - 3., 3., WOOD);
        }
        3 => {
            s.circle(x, y, 21., c);
            s.circle(x + 9., y - 5., 18., NIGHT);
        }
        _ => {
            for j in -2..=2 {
                s.line(
                    (x, y + 18.),
                    (x + 10. * j as f32, y - 22. + (j * j) as f32 * 3.),
                    6.,
                    c,
                );
            }
        }
    }
}

pub(super) fn lantern(s: &mut Scene, i: usize, sheet: Option<u8>, stamp: Option<Stamp>) {
    let done = stamp.is_some();
    for x in [208., 792.] {
        s.line((x, 54.), (x, 295.), 5., INK);
        cards::parol(s, x, 310., true);
    }
    let outlet = |s: &mut Scene, x: f32, y: f32, shape: usize| {
        s.circle(x, y, 85., PAPER);
        s.circle(x, y, 76., NIGHT);
        let holes = [[0, 1, 2], [0, 1, 3], [0, 2, 4]][shape];
        for (j, n) in holes.into_iter().enumerate() {
            cutout(s, x + [0., -33., 33.][j], y + [-36., 21., 21.][j], n, GOLD)
        }
    };
    if done {
        disc(s, 500., 296., 181., GOLD);
        s.circle(500., 296., 164., NIGHT);
        cards::parol(s, 500., 259., true);
        cutout(
            s,
            500.,
            392.,
            if stamp == Some(Stamp::Fish) { 2 } else { 1 },
            IVORY,
        );
        if stamp == Some(Stamp::Fish) {
            s.line((527., 390.), (592., 352.), 4., IVORY);
            cutout(s, 606., 344., 3, GOLD);
        }
    } else {
        if let Some(a) = sheet {
            outlet(s, 500., 196., usize::from(a));
        } else {
            star(s, 500., 195., 22.);
        }
        for j in 0..3 {
            let x = 314. + j as f32 * 186.;
            if i == j {
                s.circle(x, 393., 94., TEAL);
            }
            outlet(s, x, 393., j);
            if Some(j as u8) == sheet {
                bow(s, x, 467.)
            }
        }
        if i == 3 {
            star(s, 500., 95., 19.)
        }
    }
}

pub(super) fn fleet(s: &mut Scene, i: usize, boat: Option<u8>, guide: Guide, done: bool) {
    let crews = [Guide::Fantail, Guide::Pony, Guide::Bell];
    for (j, crew) in crews.into_iter().enumerate() {
        let x = 195. + j as f32 * 305.;
        let answer = if done {
            crew == guide
        } else {
            boat == Some(j as u8)
        };
        let active = answer || (!done && boat.is_none() && i == j);
        let y = if active { 341. } else { 441. };
        let paint = [FIR, CRIMSON, [56, 108, 174]][j];
        s.rect(x - 61., y - 117., 122., 61., IVORY);
        for n in 0..4 {
            s.rect(x - 51. + n as f32 * 27., y - 106., 21., 32., NIGHT);
        }
        s.rect(x - 69., y - 125., 138., 13., paint);
        s.rect(x - 3., y - 186., 6., 62., INK);
        for n in 0..13 {
            let r = 15. - n as f32;
            s.rect(
                x + n as f32 * 5.,
                y - 168. - r,
                5.,
                r * 2.,
                if n < 5 { GOLD } else { paint },
            );
        }
        s.line((x - 100., y - 55.), (x + 100., y - 55.), 55., INK);
        s.line((x - 91., y - 52.), (x + 91., y - 52.), 38., paint);
        s.rect(
            x - 133.,
            y - 78.,
            266.,
            10.,
            if active { GOLD } else { PAPER },
        );
        bulbs(s, (x - 113., y - 83.), (x + 113., y - 83.), 25., 0.8);
        s.line((x - 108., y - 14.), (x + 107., y - 14.), 4., TEAL);
        if active && !answer {
            star(s, x, y + 27., 15.)
        }
        if answer {
            if done {
                mail(s, x, y + 44., 1.85);
                mark(s, x, y + 44., crew);
            } else {
                s.rect(x - 86., y + 9., 172., 51., INK);
                for (p, n) in crew.rhythm().into_iter().enumerate() {
                    taps(s, x - 40. + p as f32 * 80., y + 34., n, TEAL)
                }
                if i == 0 {
                    mail(s, x, y + 97., 0.82);
                } else {
                    star(s, x, y + 99., 15.);
                }
            }
        }
    }
    if !done {
        s.rect(378., 508., 244., 51., PAPER);
        for (p, n) in guide.rhythm().into_iter().enumerate() {
            taps(s, 446. + p as f32 * 108., 534., n, WOOD)
        }
        mark(s, 306., 532., guide);
    }
}

fn flower(s: &mut Scene, x: f32, y: f32, c: Color) {
    for n in 0..5 {
        let a = n as f32 * TAU / 5.;
        s.circle(x + 14. * a.sin(), y + 14. * a.cos(), 11., c);
    }
    s.circle(x, y, 8., GOLD);
}

pub(super) fn studio(s: &mut Scene, i: usize, voice: u8, ready: bool, stamp: Option<Stamp>) {
    let done = stamp.is_some();
    if ready || done {
        let chorus = stamp == Some(Stamp::Chorus) || (!done && i == 1);
        for j in 0..if chorus { 6 } else { 2 } {
            let x = if chorus {
                122. + j as f32 * 112. + if j >= 3 { 196. } else { 0. }
            } else {
                287. + j as f32 * 426.
            };
            let y = 376. - (j % 2) as f32 * 46.;
            let hue = [CRIMSON, FIR, HONEY, TEAL][j % 4];
            if chorus {
                s.circle(x, y, 53., hue);
                s.rect(x - 52., y, 104., 111. - (y - 376.), hue);
                let skin = [PAPER, [205, 120, 76], [248, 161, 97], [155, 85, 61], PAPER][j % 5];
                let hair = [INK, WOOD, INK, INK][j % 4];
                s.circle(x, y - 72., 39., hair);
                s.circle(x, y - 62., 32., skin);
                s.circle(x - 14., y - 90., 16., hair);
                for d in [-1., 1.] {
                    s.circle(x + d * 13., y - 63., 4., INK);
                    s.circle(x + d * 19., y - 51., 4., HONEY);
                    let left = if d < 0. { -34. } else { 1. };
                    s.rect(x + left, y + 13., 33., 43., IVORY);
                    for row in 0..3 {
                        s.rect(x + left + 4., y + 22. + row as f32 * 8., 24., 3., WOOD)
                    }
                    s.circle(x + d * 36., y + 43., 11., skin);
                }
                s.circle(x, y - 46., 7., WOOD);
                flower(s, x + 26., y - 96., if j % 2 == 0 { RED } else { IVORY });
                note(s, x - 14., y - 155., GOLD);
            } else {
                for d in [-1., 1.] {
                    s.rect(x + d * 56. - 6., 248., 12., 246., FIR);
                }
                for n in 0..4 {
                    s.rect(x - 65., 269. + n as f32 * 39., 130., 22., TEAL);
                }
                s.rect(x - 85., 420., 170., 18., PAPER);
                s.rect(x - 38., 367., 76., 52., IVORY);
                s.circle(x + 37., 389., 18., IVORY);
                s.circle(x + 37., 389., 9., FIR);
                flower(s, x - 42., 270., RED);
            }
        }
    } else {
        s.rect(222., 266., 556., 251., INK);
        s.rect(233., 278., 534., 225., WOOD);
        for (n, level) in [voice, 4 - voice].into_iter().enumerate() {
            let x = 319. + n as f32 * 362.;
            s.rect(x - 64., 296., 128., 186., NIGHT);
            for k in 0..4 {
                let paint = if k < level {
                    if n == 0 {
                        TEAL
                    } else {
                        GOLD
                    }
                } else {
                    INK
                };
                s.rect(x - 42., 429. - 42. * k as f32, 84., 27., paint);
            }
            s.rect(
                x - 72.,
                455. - 42. * level as f32,
                144.,
                11.,
                if i == n { IVORY } else { RED },
            );
            flower(s, x, 250., if n == 0 { IVORY } else { RED });
        }
    }
    s.rect(490., 297., 20., 224., INK);
    oval(s, 500., 518., 83., 16., INK);
    s.line((500., 278.), (500., 372.), 89., INK);
    s.line((500., 265.), (500., 339.), 74., PAPER);
    for n in 0..6 {
        s.rect(473., 251. + n as f32 * 19., 54., 9., WOOD)
    }
    for dx in [-48., 48.] {
        s.rect(495. + dx, 296., 10., 91., HONEY);
    }
    s.rect(445., 377., 110., 13., GOLD);
    flower(s, 505., 389., RED);
    if i == 2 && !done && !ready {
        star(s, 500., 204., 21.)
    }
}
