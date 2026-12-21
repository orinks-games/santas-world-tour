use super::*;

fn glass(s: &mut Scene, x: f32, y: f32) {
    oval(s, x, y + 40., 54., 11., PAPER);
    s.line((x, y + 18.), (x, y - 17.), 46., IVORY);
    s.circle(x, y + 11., 30., IVORY);
    s.line((x, y + 18.), (x, y - 11.), 34., HONEY);
    s.circle(x, y + 11., 24., WOOD);
    s.line((x + 9., y - 12.), (x + 32., y - 64.), 5., INK);
    s.circle(x + 31., y - 65., 5., GOLD);
    s.rect(x - 27., y - 39., 54., 7., PAPER);
}

pub(super) fn courtyard(s: &mut Scene, i: usize, door: u8, done: bool) {
    if done {
        for x in [240., 760.] {
            glass(s, x, 421.)
        }
        oval(s, 500., 508., 121., 18., INK);
        s.line((500., 459.), (500., 371.), 113., IVORY);
        s.circle(500., 449., 66., IVORY);
        s.line((500., 459.), (500., 384.), 87., HONEY);
        s.circle(500., 446., 54., WOOD);
        s.rect(411., 327., 178., 18., PAPER);
        s.line((320., 314.), (707., 314.), 11., IVORY);
        oval(s, 337., 312., 49., 15., PAPER);
        s.rect(402., 273., 196., 38., FIR);
        s.rect(430., 234., 140., 39., IVORY);
        s.rect(459., 212., 82., 22., RED);
        for n in 0..5 {
            s.rect(443. + n as f32 * 24., 243., 16., 20., NIGHT)
        }
        star(s, 500., 290., 10.);
        return;
    }
    for j in 0..4 {
        let x = 182. + 212. * j as f32;
        let selected = usize::from(door) == j;
        let edge = if selected { GOLD } else { WOOD };
        for (r, c) in [
            (98., INK),
            (91., edge),
            (78., if selected { FIR } else { NIGHT }),
        ] {
            s.circle(x, 282., r, c);
            s.rect(x - r, 282., r * 2., 205., c);
        }
        for dx in [-45., 0., 45.] {
            s.rect(x + dx, 372., 4., 104., INK);
        }
        s.circle(x + 54., 401., 10., GOLD);
        if selected {
            match j {
                0 => {
                    s.line((x - 48., 304.), (x + 48., 245.), 11., GOLD);
                    s.line((x - 24., 290.), (x + 24., 259.), 36., PAPER);
                }
                1 => {
                    disc(s, x, 290., 48., IVORY);
                    s.line((x, 290.), (x, 251.), 7., INK);
                    s.line((x, 290.), (x + 31., 290.), 7., INK);
                    s.circle(x, 290., 7., RED);
                }
                2 => glass(s, x, 290.),
                _ => {
                    s.circle(x, 314., 31., HONEY);
                    s.circle(x, 278., 23., HONEY);
                    s.line((x, 223.), (x, 335.), 8., WOOD);
                    s.line((x - 36., 325.), (x + 42., 280.), 4., IVORY);
                }
            }
            if i == 2 {
                mail(s, x, 446., 0.92)
            } else {
                star(s, x + if i == 0 { 48. } else { -48. }, 161., 15.);
            }
        } else {
            s.circle(x, 296., 38., INK);
            s.circle(x, 296., 28., WOOD);
            s.circle(x, 296., 18., NIGHT);
        }
    }
}

pub(super) fn press(s: &mut Scene, i: usize, beats: [u8; 2], guide: Guide, done: bool) {
    s.rect(198., 454., 604., 51., INK);
    s.rect(217., 457., 566., 37., CRIMSON);
    for x in [263., 737.] {
        s.rect(x - 25., 228., 50., 231., INK);
        s.rect(x - 18., 244., 36., 208., FIR);
        for y in [262., 406.] {
            s.rect(x - 26., y, 52., 21., GOLD)
        }
    }
    for j in 0..10 {
        let x = 193. + j as f32 * 61.;
        let c = if j % 2 == 0 { RED } else { PAPER };
        s.rect(x, 166., 62., 57., c);
        s.circle(x + 31., 220., 31., c);
    }
    s.rect(177., 152., 646., 19., GOLD);
    mark(s, 500., 157., guide);
    if done {
        s.rect(309., 258., 382., 297., INK);
        s.rect(316., 264., 368., 285., IVORY);
        for x in [381., 500., 619.] {
            for y in [337., 472.] {
                mark(s, x, y, guide);
                s.line((x - 28., y + 53.), (x + 22., y + 49.), 4., FIR);
            }
        }
    } else {
        for (j, n) in beats.into_iter().enumerate() {
            let x = 404. + 192. * j as f32;
            disc(s, x, 349., 89., if i == j { IVORY } else { HONEY });
            for k in 0..12 {
                let a = TAU * k as f32 / 12.;
                s.circle(x + 77. * a.sin(), 349. + 77. * a.cos(), 6., WOOD);
            }
            disc(s, x, 349., 58., NIGHT);
            taps(s, x, 349., n, GOLD);
        }
        s.rect(332., 460., 336., 76., PAPER);
        for (j, n) in guide.rhythm().into_iter().enumerate() {
            taps(s, 409. + 182. * j as f32, 502., n, INK)
        }
        mark(s, 500., 500., guide);
    }
    let end = if done { 412. } else { 240. };
    s.line((750., 334.), (840., end), 22., HONEY);
    disc(s, 840., end, 28., if i == 2 { GOLD } else { RED });
    for x in [115., 889.] {
        cards::horse(s, x, 443., PAPER);
    }
}

fn boot(s: &mut Scene, x: f32, y: f32, d: f32, c: Color) {
    s.rect(x - 26., y - 68., 52., 72., c);
    s.line((x - 6. * d, y), (x + 37. * d, y), 39., c);
    s.rect(x - 32., y - 74., 64., 13., HONEY);
    s.line((x - d * 22., y + 21.), (x + d * 54., y + 21.), 10., INK);
}

fn oak(s: &mut Scene, x: f32, y: f32, lean: f32) {
    let cx = x + lean;
    s.line((x, y), (cx, y - 112.), 16., WOOD);
    for d in [-1., 1.] {
        s.line(
            (x + lean * 0.45, y - 51.),
            (cx + d * 39., y - 101.),
            9.,
            WOOD,
        );
        s.circle(cx + d * 37., y - 107., 36., FIR);
    }
    s.circle(cx, y - 135., 47., FIR);
    s.circle(cx - 23., y - 128., 31., TEAL);
    for dx in [-34., 7., 31.] {
        s.circle(cx + dx, y - 102. - (dx * 0.8).abs(), 8., GOLD)
    }
}

pub(super) fn comic(s: &mut Scene, i: usize, drawn: bool, stamp: Option<Stamp>) {
    let dance = stamp == Some(Stamp::Ballet) || (stamp.is_none() && i == 1);
    if drawn || stamp.is_some() {
        let n = if dance { 2 } else { 5 };
        if dance {
            for d in [-1., 1.] {
                for k in 0..4 {
                    let x = 500. + d * (295. + k as f32 * 39.);
                    s.line(
                        (x, 106.),
                        (x + d * 78., 338.),
                        55.,
                        if k % 2 == 0 { RED } else { CRIMSON },
                    );
                    s.line(
                        (x + d * 78., 338.),
                        (x, 457.),
                        55.,
                        if k % 2 == 0 { RED } else { CRIMSON },
                    );
                }
                bow(s, 500. + d * 404., 343.);
            }
            for j in 0..11 {
                s.circle(180. + 64. * j as f32, 509., 12., GOLD);
            }
        }
        for k in 0..n {
            let x = if dance {
                370. + k as f32 * 260.
            } else {
                164. + k as f32 * 168.
            };
            let d = if k % 2 == 0 { -1. } else { 1. };
            let y = if dance { 399. + d * 36. } else { 451. };
            oak(s, x, y - 58., if dance { d * 54. } else { 0. });
            boot(s, x, y, d, if k % 2 == 0 { RED } else { TEAL });
            if dance {
                note(s, x + 92. * d, y - 149., GOLD);
                star(s, x, 477., 15.)
            }
        }
    } else {
        for k in 0..3 {
            let x = 202. + 298. * k as f32;
            s.rect(x - 143., 181., 286., 327., INK);
            s.rect(
                x - 134.,
                190.,
                268.,
                309.,
                if k == 1 { IVORY } else { PAPER },
            );
            if k == 1 {
                s.rect(x - 134., 197., 268., 6., RED)
            }
            for d in [-1., 1.] {
                let a = x + 57. * d;
                if k == 0 {
                    s.circle(a, 362., 26., HONEY);
                    oval(s, a, 344., 33., 15., WOOD);
                    s.line((a, 346.), (a + 8., 319.), 7., FIR);
                    s.rect(x - 130., 387., 260., 107., WOOD);
                } else if k == 1 && i == 1 {
                    s.line((a - 11., 427.), (a + 20., 270.), 18., FIR);
                    s.line((a + 20., 271.), (a + 40., 251.), 14., FIR);
                } else {
                    if k == 2 {
                        oak(s, a, 395., 0.)
                    }
                    boot(s, a, if k == 2 { 451. } else { 367. }, d, CRIMSON);
                    if k == 1 && i == 2 {
                        for dy in [0., 19., 38.] {
                            s.line((a, 314.), (a + d * 43., 239. + dy), 15., FIR);
                        }
                    } else if k == 1 {
                        for dx in [-36., 0., 36.] {
                            s.line((a, 393.), (a + dx, 437.), 7., WOOD);
                            s.line((a + dx, 437.), (a + dx + 10., 458.), 5., WOOD);
                        }
                    }
                }
            }
        }
    }
}

fn puppet(s: &mut Scene, x: f32, y: f32, k: f32) {
    for d in [-1., 1.] {
        s.line(
            (x + d * 9. * k, y + 27. * k),
            (x + d * 18. * k, y + 57. * k),
            11. * k,
            PAPER,
        );
        s.line(
            (x, y + 20. * k),
            (x + d * 30. * k, y + 6. * k),
            9. * k,
            TEAL,
        );
        s.circle(x + d * 30. * k, y + 6. * k, 6. * k, PAPER);
        s.line(
            (x + d * 30. * k, y + 6. * k),
            (x + d * 28. * k, y - 63. * k),
            2. * k,
            PAPER,
        );
    }
    s.rect(x - 16. * k, y + 9. * k, 32. * k, 31. * k, RED);
    s.circle(x, y, 19. * k, PAPER);
    for d in [-1., 1.] {
        s.circle(x + d * 8. * k, y, 3. * k, INK);
    }
    s.rect(x - 24. * k, y - 35. * k, 48. * k, 24. * k, INK);
    s.rect(x - 30. * k, y - 14. * k, 60. * k, 8. * k, GOLD);
}

pub(super) fn theatre(s: &mut Scene, i: usize, floor: u8, loaded: bool, done: bool) {
    let stop = if done { 3 } else { floor };
    for j in 0..5 {
        let y = 439. - j as f32 * 82.;
        let on = j == stop;
        s.rect(187., y - 40., 237., 84., INK);
        s.rect(208., y - 37., 188., 75., if on { HONEY } else { NIGHT });
        for n in 0..j {
            s.circle(146., y - 20. + n as f32 * 14., 5., GOLD);
        }
        if j == 0 {
            s.rect(136., y, 19., 5., GOLD)
        }
        if on {
            s.rect(207., y - 35., 190., 68., if done { FIR } else { GOLD });
            s.rect(211., y - 31., 180., 60., WOOD);
            if loaded && !done {
                puppet(s, 302., y - 6., 0.58);
            } else {
                star(s, 302., y, 12.);
            }
        } else {
            for dx in [-43., 43.] {
                s.rect(282. + dx, y - 19., 37., 38., [74, 81, 114])
            }
        }
        s.rect(181., y + 36., 249., 6., TEAL);
    }
    if !loaded && !done {
        puppet(s, 470., 271., 0.86)
    }
    s.rect(527., 155., 350., 340., INK);
    s.rect(542., 168., 320., 318., NIGHT);
    s.rect(506., 144., 392., 30., HONEY);
    for d in [-1., 1.] {
        for n in 0..3 {
            let x = 702. + d * (76. + n as f32 * 34.);
            let edge = if done { 702. + 158. * d } else { x };
            s.line(
                (x, 192.),
                (edge, 329.),
                65.,
                if n == 1 { CRIMSON } else { RED },
            );
            s.line(
                (edge, 329.),
                (x, 450.),
                54.,
                if n == 1 { CRIMSON } else { RED },
            );
        }
        bow(s, 702. + d * 138., 324.);
    }
    bulbs(s, (539., 160.), (865., 160.), 47., 1.2);
    if done {
        puppet(s, 702., 327., 2.3)
    } else {
        star(s, 702., 313., 23.);
        for j in 0..3 {
            disc(
                s,
                250. + j as f32 * 56.,
                527.,
                18.,
                if j == i { GOLD } else { RED },
            );
        }
    }
}
fn parcel(s: &mut Scene, x: f32, y: f32, j: usize) {
    match j {
        0 => {
            for n in 0..6 {
                s.rect(
                    x - 48. + n as f32 * 16.,
                    y - 28.,
                    16.,
                    56.,
                    if n % 2 == 0 { RED } else { PAPER },
                );
            }
            for n in 0..5 {
                s.rect(x + 47., y - 27. + n as f32 * 11., 16., 7., PAPER)
            }
        }
        1 => {
            disc(s, x, y - 3., 43., TEAL);
            peak(s, x, y - 35., 20., 54., FIR);
            for (dx, dy) in [(-24., -12.), (18., -24.), (26., 8.), (-9., 10.)] {
                s.circle(x + dx, y + dy, 5., IVORY)
            }
            s.rect(x - 38., y + 21., 76., 20., WOOD);
        }
        2 => {
            oval(s, x, y + 9., 46., 24., GOLD);
            s.circle(x - 20., y - 17., 22., GOLD);
            s.circle(x - 24., y - 21., 5., INK);
            s.line((x - 39., y - 13.), (x - 57., y - 13.), 10., RED);
            oval(s, x + 11., y + 12., 23., 10., HONEY);
        }
        _ => {
            s.rect(x - 49., y - 31., 98., 66., CRIMSON);
            s.rect(x - 55., y - 33., 110., 12., RED);
            s.rect(x - 7., y - 33., 14., 68., GOLD);
            bow(s, x, y - 38.);
        }
    }
}

pub(super) fn sled(s: &mut Scene, i: usize, left: u8, stamp: Option<Stamp>) {
    let mask = match stamp {
        Some(Stamp::Tin) => 9,
        Some(Stamp::Globe) => 6,
        _ => left,
    };
    let done = stamp.is_some();
    let mut count = [0, 0];
    let weight = crate::season::weight(mask);
    s.line((103., 499.), (872., 499.), 16., GOLD);
    s.line((872., 499.), (915., 454.), 16., GOLD);
    for x in [202., 405., 603., 801.] {
        s.rect(x - 9., 433., 18., 70., HONEY)
    }
    for (k, total) in [weight, 10 - weight].into_iter().enumerate() {
        let x = 294. + k as f32 * 412.;
        s.rect(x - 163., 129., 326., 48., WOOD);
        s.rect(x - 156., 134., 312., 38., PAPER);
        s.rect(x - 2., 134., 4., 38., WOOD);
        for j in 0..10 {
            let chip = x - 135. + 30. * j as f32;
            s.circle(chip, 153., 12., INK);
            if j < total {
                s.circle(chip, 153., 9., if total == 5 { TEAL } else { GOLD });
            }
        }
        for d in [-1., 1.] {
            s.line((x + 130. * d, 179.), (x + 159. * d, 237.), 9., GOLD);
        }
        s.rect(x - 168., 229., 336., 217., HONEY);
        s.rect(x - 160., 238., 320., 195., NIGHT);
    }
    for j in 0..4 {
        let k = usize::from(mask & (1 << j) == 0);
        let x = 226. + k as f32 * 412. + 138. * (count[k] % 2) as f32;
        let y = 377. - (count[k] / 2) as f32 * 95.;
        if i == j && !done {
            disc(s, x, y, 58., IVORY);
        }
        parcel(s, x, y, j);
        count[k] += 1;
    }
    for x in [294., 706.] {
        s.rect(x - 178., 416., 356., 51., WOOD);
        s.rect(x - 178., 417., 356., 8., HONEY);
        s.rect(x - 174., 431., 348., 27., CRIMSON);
        for dx in [-136., -72., 0., 72., 136.] {
            star(s, x + dx, 443., 7.)
        }
    }
    if done || i == 4 {
        bow(s, 902., 461.)
    }
}

pub(super) fn book(s: &mut Scene, i: usize, room: u8, stamp: Option<Stamp>) {
    let open = match stamp {
        Some(Stamp::Attic) => 2,
        Some(Stamp::Kitchen) => 1,
        _ => room,
    };
    let done = stamp.is_some();
    s.rect(119., 190., 762., 324., CRIMSON);
    for x in [135., 500.] {
        s.rect(x, 176., 365., 324., PAPER);
        oval(s, x + 182., 178., 182., 37., IVORY);
        s.rect(x, 178., 365., 302., IVORY);
    }
    s.rect(493., 178., 14., 319., HONEY);
    s.rect(539., 171., 23., 357., RED);
    if open == 0 {
        s.circle(313., 290., 103., WOOD);
        s.rect(210., 290., 206., 167., WOOD);
        s.circle(313., 290., 94., if i == 0 { TEAL } else { FIR });
        s.rect(219., 290., 188., 158., if i == 0 { TEAL } else { FIR });
        s.circle(367., 354., 13., GOLD);
        for n in 0..7 {
            s.rect(
                588. + n as f32 * 32.,
                421. - n as f32 * 32.,
                47.,
                33.,
                if i == 1 { RED } else { CRIMSON },
            );
        }
        let paint = if i == 2 { GOLD } else { HONEY };
        s.circle(713., 401., 23., paint);
        s.circle(713., 401., 12., IVORY);
        s.rect(713., 395., 101., 12., paint);
        s.rect(786., 400., 11., 26., paint);
    } else if open == 1 {
        if done {
            peak(s, 316., 203., 142., 101., RED);
            s.rect(211., 302., 210., 153., WOOD);
            s.rect(228., 337., 69., 118., NIGHT);
            s.rect(319., 333., 84., 72., GOLD);
            for n in 0..3 {
                oval(s, 361., 354. + n as f32 * 17., 29., 7., HONEY);
            }
        } else {
            s.circle(311., 315., 102., if i == 0 { GOLD } else { TEAL });
            s.rect(192., 211., 232., 106., IVORY);
            s.rect(188., 311., 246., 16., FIR);
        }
        s.rect(614., 274., 176., 158., if i == 1 { TEAL } else { FIR });
        s.rect(601., if done { 207. } else { 253. }, 202., 28., RED);
        for n in 0..3 {
            star(s, 664. + 33. * n as f32, 388. - 35. * n as f32, 14.);
        }
        if done {
            mail(s, 703., 267., 1.1)
        }
    } else {
        s.rect(
            183.,
            213.,
            268.,
            211.,
            if i == 0 { TEAL } else { [100, 155, 177] },
        );
        for (x, y) in [(246., 313.), (369., 267.), (386., 367.)] {
            oval(s, x, y, 44., 19., FIR)
        }
        if !done {
            s.rect(363., 199., 63., 240., GOLD);
            disc(s, 394., 211., 31., HONEY)
        }
        peak(s, 714., 224., 68., 121., if i == 1 { RED } else { HONEY });
        s.line((628., 365.), (808., 365.), 22., INK);
        s.rect(649., 373., 128., 38., CRIMSON);
        s.line((594., 418.), (833., 418.), 7., TEAL);
    }
    if !done && i == 2 && open > 0 {
        star(s, 550., 514., 14.)
    }
}
