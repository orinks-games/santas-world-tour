//! A second view of the gate. Santa takes the empty place at the table.
use super::{
    cards::{horse, note, oval},
    frame, garden, star, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use crate::{
    home::{Christmas, Opening},
    progress::Ending,
};
use std::f32::consts::TAU;

const JAM: [u8; 3] = [130, 37, 66];
const COCOA: [u8; 3] = [83, 47, 52];

fn santa(s: &mut Scene) {
    let skin = [221, 143, 102];
    // Coat and sleeve reaching for the mug.
    s.circle(191., 485., 139., CRIMSON);
    s.circle(205., 489., 123., RED);
    s.line((203., 454.), (327., 462.), 63., CRIMSON);
    s.line((285., 435.), (282., 485.), 22., IVORY);
    s.circle(329., 463., 33., COCOA);
    s.circle(215., 343., 86., IVORY);
    for j in 0..9 {
        let a = j as f32 * 0.31;
        s.circle(214. + a.cos() * 62., 364. + a.sin() * 63., 31., IVORY);
    }
    s.circle(229., 320., 61., skin);
    s.circle(202., 328., 13., [240, 114, 88]);
    for x in [226., 270.] {
        s.circle(x, 309., 7., INK);
        s.circle(x + 2., 307., 2., IVORY);
        s.line((x - 9., 296.), (x + 4., 294.), 7., IVORY);
    }
    s.circle(250., 363., 13., COCOA);
    oval(s, 226., 350., 31., 14., IVORY);
    oval(s, 277., 350., 31., 14., IVORY);
    s.circle(253., 333., 17., [241, 119, 86]);
    s.circle(257., 329., 4., [255, 184, 135]);
    // Floppy knitted cap.
    s.line((212., 248.), (122., 212.), 76., CRIMSON);
    s.line((119., 210.), (89., 275.), 42., RED);
    oval(s, 210., 232., 78., 48., RED);
    s.circle(83., 284., 25., IVORY);
    s.line((134., 289.), (285., 264.), 34., IVORY);
    for j in 0..9 {
        s.circle(134. + j as f32 * 19., 289. - j as f32 * 3., 18., IVORY);
    }
    star(s, 242., 221., 13.);
}

fn recorder(s: &mut Scene, tape: bool) {
    s.line((852., 373.), (932., 244.), 8., INK);
    s.circle(932., 244., 12., RED);
    s.rect(671., 353., 257., 141., INK);
    s.rect(678., 360., 243., 123., TEAL);
    if tape {
        s.rect(696., 372., 207., 87., INK);
        for x in [748., 851.] {
            s.circle(x, 416., 34., IVORY);
            s.circle(x, 416., 26., COCOA);
            for j in 0..5 {
                let t = TAU * j as f32 / 5.;
                s.circle(x + 16. * t.cos(), 416. + 16. * t.sin(), 6., GOLD);
            }
        }
        s.line((748., 445.), (851., 445.), 5., RED);
    } else {
        s.rect(691., 373., 115., 92., INK);
        for j in 0..7 {
            s.rect(700., 381. + j as f32 * 12., 95., 5., GOLD);
        }
        s.rect(821., 378., 85., 24., IVORY);
        s.rect(868., 377., 6., 25., CRIMSON);
        for x in [840., 890.] {
            s.circle(x, 437., 20., INK);
            s.circle(x, 437., 14., IVORY);
        }
    }
    note(s, 797., 300., GOLD);
}

pub(crate) fn homecoming(s: &mut Scene, night: Christmas, finished: bool) {
    garden(s, if finished { 1. } else { 0.72 }, true);
    santa(s);
    // The red tartan cloth leaves Maia, Grandpa and the bell just visible.
    s.rect(0., 491., 1000., 109., JAM);
    for i in 0..12 {
        s.rect(34. + 84. * i as f32, 491., 33., 109., CRIMSON);
    }
    for i in 0..3 {
        s.rect(0., 498. + 36. * i as f32, 1000., 4., RED);
    }
    s.rect(0., 491., 1000., 8., GOLD);
    for x in [349., 599.] {
        s.circle(x - 31., 498., 20., IVORY);
        s.circle(x - 31., 498., 13., JAM);
        s.rect(x - 34., 469., 68., 67., IVORY);
        oval(s, x, 470., 34., 9., IVORY);
        oval(s, x, 470., 27., 6., COCOA);
        s.rect(x - 34., 494., 68., 15., TEAL);
        s.circle(x, 502., 13., TEAL);
        star(s, x, 502., 8.);
    }
    oval(s, 468., 531., 72., 20., IVORY);
    for (x, y) in [(446., 524.), (489., 526.), (467., 513.)] {
        s.circle(x, y, 22., GOLD);
        for j in 0..4 {
            s.circle(
                x - 9. + (j * 27 % 17) as f32,
                y - 9. + (j * 11 % 20) as f32,
                3.,
                COCOA,
            );
        }
    }
    match night.opening {
        Opening::Gate(_) => {
            s.circle(782., 339., 32., GOLD);
            s.circle(782., 339., 20., COCOA);
            s.circle(782., 386., 54., GOLD);
            for i in 0..20 {
                let d = 54. + (i as f32 / 4.).powi(2);
                s.rect(782. - d, 382. + i as f32 * 4., 2. * d, 5., GOLD);
            }
            s.circle(782., 473., 19., COCOA);
            s.line((694., 462.), (870., 462.), 14., IVORY);
            s.line((751., 365.), (751., 414.), 9., IVORY);
            star(s, 877., 331., 21.);
        }
        Opening::Harbour(m) => super::outing::model(s, 782., 465., 0.62, m, 0.),
        Opening::Radio(_) => recorder(s, false),
        Opening::Parcel(_) => recorder(s, true),
    }
    if finished {
        for (x, y, c) in [
            (372., 235., GOLD),
            (456., 188., IVORY),
            (554., 164., GOLD),
            (661., 199., IVORY),
        ] {
            note(s, x, y, c);
        }
        match night.ending {
            Ending::Maker => horse(s, 837., 504., [201, 120, 63]),
            Ending::Keeper => {
                for j in 0..8 {
                    let w = 12. + j as f32 * 1.5;
                    s.rect(
                        921. - w,
                        421. + j as f32 * 15.,
                        2. * w,
                        15.,
                        if j % 2 == 0 { IVORY } else { RED },
                    );
                }
                s.rect(904., 387., 34., 35., INK);
                star(s, 921., 405., 14.);
            }
            Ending::Choir => {
                for j in 0..3 {
                    note(s, 842. + j as f32 * 41., 536. - (j % 2) as f32 * 13., GOLD);
                }
            }
        }
    }
    frame(s);
}
