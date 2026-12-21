//! Santa's pauses are still illustrations, including the porch-light memory.
use super::super::{frame, star};
use super::{
    blend, bulbs, chair, cup, fill, speaker, window, Color, Scene, CREAM, DEEP, GOLD, INK, IVORY,
    RED, SLATE, TEAL, TERRA, WOOD,
};
use crate::{City, Page, Run};

fn darkness(s: &mut Scene) {
    for y in (0..600).step_by(5) {
        s.rect(
            0.,
            y as f32,
            1000.,
            6.2,
            blend([15, 24, 53], [57, 58, 86], y as f32 / 600.),
        );
    }
    for i in 0..44 {
        let x = 12. + (i * 137 % 977) as f32;
        let y = 13. + (i * 31 % 234) as f32;
        s.circle(x, y, if i % 5 == 0 { 2. } else { 1. }, [199, 202, 204]);
    }
}

fn porch(s: &mut Scene, memory: bool, lantern: bool) {
    darkness(s);
    fill(
        s,
        &[
            (78., 277.),
            (467., 109.),
            (933., 181.),
            (977., 236.),
            (971., 554.),
            (87., 549.),
        ],
        [75, 54, 69],
    );
    fill(
        s,
        &[
            (66., 276.),
            (464., 91.),
            (932., 167.),
            (978., 213.),
            (437., 173.),
        ],
        [47, 40, 63],
    );
    s.line((68., 277.), (437., 173.), 10., [136, 94, 90]);
    s.line((437., 173.), (974., 219.), 12., WOOD);
    for y in (270..539).step_by(22) {
        s.rect(104., y as f32, 848., 2., [114, 72, 76]);
    }
    // Amber kitchen window with curtains, the table and two waiting places.
    s.rect(547., 263., 343., 222., DEEP);
    s.rect(555., 270., 327., 206., [182, 108, 88]);
    s.rect(566., 283., 305., 181., [236, 172, 113]);
    fill(
        s,
        &[
            (566., 283.),
            (638., 283.),
            (623., 392.),
            (605., 454.),
            (568., 455.),
        ],
        TERRA,
    );
    fill(
        s,
        &[
            (871., 283.),
            (792., 283.),
            (807., 385.),
            (829., 447.),
            (871., 454.),
        ],
        TERRA,
    );
    s.line((571., 393.), (624., 391.), 4., GOLD);
    s.line((811., 391.), (865., 393.), 4., GOLD);
    chair(s, 645., 441.);
    chair(s, 800., 441.);
    super::super::cards::oval(s, 727., 418., 103., 22., WOOD);
    super::super::cards::oval(s, 727., 411., 102., 15., [181, 86, 80]);
    for (x, c) in [(686., IVORY), (770., TEAL)] {
        s.circle(x + 16., 400., 6., WOOD);
        s.rect(x - 11., 394., 25., 17., c);
        super::super::cards::oval(s, x + 1., 393., 13., 4., IVORY);
    }
    s.line((724., 283.), (724., 320.), 5., DEEP);
    fill(
        s,
        &[(702., 321.), (746., 321.), (769., 346.), (680., 346.)],
        CREAM,
    );
    s.rect(716., 271., 11., 204., WOOD);
    s.rect(555., 373., 327., 7., WOOD);
    s.rect(536., 473., 365., 13., CREAM);
    // Recessed entry and the porch lamp. The spill falls onto wood steps.
    s.rect(194., 266., 211., 255., DEEP);
    s.rect(207., 273., 181., 235., [69, 92, 95]);
    s.rect(222., 288., 151., 89., DEEP);
    s.rect(233., 300., 128., 68., [123, 120, 110]);
    s.rect(291., 298., 8., 73., WOOD);
    for y in [391., 443.] {
        s.rect(229., y, 136., 35., SLATE);
        s.rect(232., y + 3., 131., 3., [115, 134, 117]);
    }
    s.circle(359., 405., 9., GOLD);
    s.line((426., 274.), (470., 274.), 6., DEEP);
    s.line((449., 256.), (449., 271.), 6., DEEP);
    fill(
        s,
        &[(433., 281.), (465., 281.), (515., 515.), (397., 515.)],
        if memory { [136, 84, 67] } else { [95, 66, 69] },
    );
    s.rect(429., 279., 39., 47., DEEP);
    s.rect(434., 285., 29., 34., if memory { GOLD } else { SLATE });
    s.rect(445., 283., 5., 39., WOOD);
    s.rect(424., 274., 49., 8., DEEP);
    s.rect(174., 505., 333., 20., [144, 96, 76]);
    s.rect(151., 525., 373., 21., [115, 78, 72]);
    s.rect(116., 546., 433., 17., WOOD);
    for x in [174., 265., 351., 448.] {
        s.line((x, 511.), (x - 31., 554.), 2., [112, 71, 64]);
    }
    for x in (45..178).step_by(21) {
        s.rect(x as f32, 470., 6., 70., [82, 97, 94]);
    }
    s.rect(37., 476., 159., 7., [130, 130, 109]);
    for (x, y) in [(154., 489.), (515., 538.), (532., 524.)] {
        s.rect(x - 20., y, 42., 28., TERRA);
        for n in 0..7 {
            s.line(
                (x, y),
                (x - 23. + n as f32 * 8., y - 16. - (n % 3) as f32 * 7.),
                5.,
                [62, 114, 94],
            );
        }
    }
    if !memory && lantern {
        s.rect(442., 466., 49., 52., DEEP);
        s.rect(448., 473., 37., 38., GOLD);
        s.circle(466., 489., 10., IVORY);
        s.line((446., 465.), (467., 448.), 5., DEEP);
        s.line((467., 448.), (488., 465.), 5., DEEP);
    } else if !memory {
        s.line((26., 490.), (175., 477.), 7., CREAM);
    }
}

fn face(s: &mut Scene, x: f32, y: f32, complexion: Color, santa: bool) {
    if !santa {
        s.circle(x, y - 9., 47., [42, 33, 55]);
    }
    s.circle(x, y, 35., complexion);
    if santa {
        s.circle(x - 1., y + 19., 31., IVORY);
        for i in 0..7 {
            s.circle(
                x - 22. + i as f32 * 7.,
                y + 29. + (i % 2) as f32 * 4.,
                13.,
                IVORY,
            );
        }
        fill(
            s,
            &[
                (x - 41., y - 22.),
                (x - 14., y - 66.),
                (x + 37., y - 46.),
                (x + 40., y - 17.),
            ],
            RED,
        );
        s.line((x - 43., y - 20.), (x + 43., y - 18.), 13., IVORY);
        s.circle(x - 18., y - 65., 11., IVORY);
    } else {
        s.line((x - 36., y - 12.), (x - 13., y - 30.), 14., [42, 33, 55]);
        s.line((x - 9., y - 33.), (x + 35., y - 18.), 13., [42, 33, 55]);
        s.circle(x - 36., y + 12., 5., GOLD);
    }
    for dx in [-11., 15.] {
        s.circle(x + dx, y - 4., 3.9, INK);
    }
    s.circle(x + 3., y + 6., 7., TERRA);
    s.line((x - 6., y + 15.), (x + 11., y + 15.), 4., WOOD);
}

fn manila(s: &mut Scene, r: &Run) {
    darkness(s);
    for x in [56., 191., 790., 921.] {
        s.rect(x - 47., 137. + x % 23., 94., 218., [94, 63, 91]);
        window(s, x - 29., 191., 56., 57., true);
        s.rect(x - 49., 155., 99., 8., [172, 105, 106]);
    }
    fill(
        s,
        &[
            (104., 155.),
            (512., 60.),
            (919., 149.),
            (809., 188.),
            (495., 116.),
            (217., 194.),
        ],
        [105, 63, 102],
    );
    bulbs(s, (25., 131.), (976., 135.), 49., 1.4);
    for (x, y) in [(170., 215.), (365., 183.), (714., 183.), (863., 225.)] {
        s.line((x, y - 60.), (x, y - 8.), 3., WOODS);
        star(s, x, y, 17.);
        s.circle(x, y, 7., TEAL);
        s.line((x - 7., y + 13.), (x - 12., y + 29.), 2., RED);
        s.line((x + 7., y + 13.), (x + 12., y + 29.), 2., RED);
    }
    fill(
        s,
        &[(117., 400.), (861., 400.), (955., 528.), (45., 528.)],
        TERRA,
    );
    s.rect(45., 524., 910., 40., WOOD);
    s.rect(45., 523., 910., 8., AMBER_STAGE);
    for n in 0..8 {
        s.line(
            (147. + n as f32 * 100., 406.),
            (119. + n as f32 * 110., 520.),
            2.,
            [144, 76, 75],
        );
    }
    speaker(s, 145., 379., true);
    speaker(s, 853., 380., true);
    let duet = r.page == Page::SantaReply && r.santa.indulged == Some(true);
    let handing_back = r.page == Page::SantaReply && r.santa.indulged == Some(false);
    // Nena stands nearest the mic. Santa steps back on the pass outcome.
    for x in [376., 419.] {
        s.line((x, 455.), (x - 2., 495.), 19., DEEP);
        s.line((x - 7., 496.), (x + 11., 496.), 11., INK);
    }
    s.circle(399., 392., 66., TEAL);
    s.rect(339., 389., 120., 73., [61, 147, 141]);
    s.line((363., 420.), (323., 458.), 19., [156, 91, 67]);
    s.line((428., 383.), (480., 358.), 20., [167, 103, 74]);
    face(s, 394., 308., [174, 111, 79], false);
    let x = if handing_back { 675. } else { 635. };
    for d in [-1., 1.] {
        s.line((x + d * 30., 454.), (x + d * 33., 493.), 23., CRIMSON_STAGE);
        s.line((x + d * 28., 495.), (x + d * 45., 495.), 15., INK);
    }
    s.circle(x, 396., 62., RED);
    s.rect(x - 52., 407., 104., 52., [173, 49, 67]);
    s.rect(x - 55., 431., 110., 10., INK);
    s.rect(x - 9., 429., 23., 14., GOLD);
    s.line(
        (x - 40., 398.),
        (
            if duet { 535. } else { x - 57. },
            if duet { 357. } else { 434. },
        ),
        20.,
        RED,
    );
    face(s, x, 308., [234, 143, 103], true);
    let mic_x = if duet { 508. } else { 476. };
    let mic_y = if handing_back { 341. } else { 352. };
    s.line(
        (mic_x - 15., mic_y + 13.),
        (mic_x + 10., mic_y - 10.),
        13.,
        DEEP,
    );
    s.circle(mic_x + 10., mic_y - 10., 9., [175, 204, 209]);
    fill(
        s,
        &[(508., 395.), (561., 384.), (584., 420.), (527., 430.)],
        DEEP,
    );
    s.line((548., 418.), (548., 483.), 7., DEEP);
    s.line((519., 487.), (578., 487.), 7., DEEP);
    s.line((480., 363.), (510., 461.), 3., INK);
    s.line((510., 461.), (763., 488.), 3., INK);
    for (x, y, c) in [
        (81., 569., [65, 47, 91]),
        (193., 568., [64, 91, 100]),
        (813., 568., [70, 52, 97]),
        (916., 571., [86, 60, 99]),
    ] {
        s.circle(x, y, 35., c);
        s.rect(x - 46., y + 12., 92., 38., c);
    }
}

const WOODS: Color = [113, 72, 78];
const AMBER_STAGE: Color = [230, 146, 93];
const CRIMSON_STAGE: Color = [146, 40, 65];

fn other(s: &mut Scene, r: &Run) {
    darkness(s);
    let played = r.page == Page::SantaReply && r.santa.indulged == Some(true);
    match r.at {
        City::Tokyo => {
            for x in [39., 725.] {
                s.rect(x, 195., 229., 308., [117, 80, 108]);
                window(s, x + 18., 243., 192., 171., true);
                for n in 0..4 {
                    s.circle(x + 40. + 46. * n as f32, 362., 11., RED);
                    s.rect(x + 22. + 46. * n as f32, 368., 36., 18., IVORY);
                }
            }
            s.rect(290., 141., 411., 395., INK);
            s.rect(301., 151., 389., 374., [93, 162, 168]);
            s.rect(312., 202., 367., 251., [63, 113, 128]);
            s.rect(312., 152., 368., 43., RED);
            for n in 0..7 {
                star(s, 345. + 49. * n as f32, 173., 8.);
            }
            for (x, col) in [(363., TEAL), (412., GOLD), (575., RED), (632., TEAL)] {
                s.circle(x, 413., 24., col);
                s.circle(x, 384., 17., col);
                s.circle(x - 11., 375., 8., col);
                s.circle(x + 11., 375., 8., col);
            }
            let y = if played { 324. } else { 410. };
            face(s, 497., y, [229, 143, 111], true);
            s.line((498., 209.), (498., y - 52.), 7., IVORY);
            s.line((478., y - 46.), (498., y - 58.), 8., IVORY);
            s.line((516., y - 46.), (498., y - 58.), 8., IVORY);
            s.rect(361., 477., 239., 35., INK);
            s.circle(575., 492., 11., GOLD);
        }
        City::Istanbul => {
            s.rect(0., 174., 1000., 275., [128, 84, 88]);
            for x in [91., 385., 677.] {
                window(s, x, 198., 226., 155., true);
            }
            fill(
                s,
                &[(131., 372.), (863., 372.), (915., 543.), (85., 543.)],
                TERRA,
            );
            s.rect(248., 292., 499., 213., DEEP);
            s.rect(263., 303., 466., 190., [216, 155, 108]);
            s.rect(486., 303., 24., 190., WOOD);
            for n in 0..12 {
                let x = 276. + (n % 6) as f32 * 36. + (n / 6) as f32 * 240.;
                let c = if n % 2 == 0 { WOOD } else { CREAM };
                fill(s, &[(x, 311.), (x + 28., 311.), (x + 14., 387.)], c);
                fill(s, &[(x, 483.), (x + 28., 483.), (x + 14., 413.)], c);
                for j in 0..(n % 4) {
                    s.circle(
                        x + 14.,
                        319. + 13. * j as f32,
                        10.,
                        if n % 2 == 0 { IVORY } else { TEAL },
                    );
                }
            }
            for x in [462., 536.] {
                let y = if played { 441. } else { 454. };
                s.rect(x - 15., y - 15., 30., 30., IVORY);
                for d in [-6., 6.] {
                    s.circle(x + d, y + d, 3., INK);
                    s.circle(x + d, y - d, 3., INK);
                }
            }
            cup(s, 810., 471., TEAL);
        }
        City::Vienna => {
            s.rect(0., 159., 1000., 288., [136, 84, 87]);
            for x in [96., 431., 757.] {
                window(s, x, 191., 145., 156., true);
            }
            for x in [33., 336., 663., 971.] {
                s.circle(x, 237., 22., GOLD);
                s.line((x, 199.), (x, 218.), 5., DEEP);
            }
            fill(
                s,
                &[(105., 394.), (888., 394.), (973., 542.), (62., 542.)],
                TERRA,
            );
            fill(
                s,
                &[
                    (263., 401.),
                    (493., 370.),
                    (741., 398.),
                    (707., 509.),
                    (479., 475.),
                    (231., 509.),
                ],
                IVORY,
            );
            s.line((493., 372.), (479., 475.), 4., WOOD);
            for side in [0., 242.] {
                s.rect(268. + side, 415., 180., 7., SLATE);
                for n in 0..5 {
                    s.rect(
                        263. + side,
                        435. + n as f32 * 9.,
                        156. - (n % 3) as f32 * 21.,
                        2.,
                        SLATE,
                    );
                }
            }
            if played {
                s.rect(541., 436., 109., 32., [180, 122, 113]);
                s.line((546., 446.), (631., 446.), 3., IVORY);
            }
            cup(s, 779., 459., CREAM);
            s.line((765., 409.), (783., 388.), 3., IVORY);
        }
        City::Montreal => {
            for x in [54., 223., 703., 874.] {
                s.rect(x, 193., 111., 153., [114, 89, 114]);
                window(s, x + 16., 230., 72., 53., true);
                s.rect(x - 10., 189., 133., 13., IVORY);
            }
            s.rect(0., 336., 1000., 264., [157, 198, 211]);
            for n in 0..23 {
                let x = 25. + (n * 123 % 928) as f32;
                let y = 361. + (n * 17 % 213) as f32;
                s.line((x, y), (x + 37., y - 9.), 2., [213, 230, 231]);
            }
            s.rect(50., 355., 900., 55., IVORY);
            s.rect(50., 362., 900., 8., RED);
            for x in [73., 258., 498., 742., 922.] {
                s.rect(x, 354., 5., 58., SLATE);
            }
            s.rect(309., 428., 380., 78., WOOD);
            s.rect(307., 419., 388., 13., TERRA);
            let x = if played { 501. } else { 650. };
            s.circle(x, 453., 48., RED);
            face(s, x, 390., [224, 143, 105], true);
            s.rect(316., 477., 375., 15., TERRA);
            cup(s, x - 95., 482., TEAL);
            s.line((798., 482.), (826., 529.), 10., SLATE);
            s.line((826., 529.), (859., 529.), 10., SLATE);
        }
        _ => unreachable!("Santa scene city"),
    }
}

pub(in crate::art) fn santa(s: &mut Scene, r: &Run) {
    match r.page {
        Page::Porch => porch(s, true, false),
        Page::Promise => porch(s, false, r.cursor == 1),
        _ if r.at == City::Manila => manila(s, r),
        _ => other(s, r),
    }
    frame(s);
}
