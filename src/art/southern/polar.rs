//! An imagined view from the dispatch desk on Adelaide Island.
use super::{blend, fill, Scene, CREAM, DEEP, GOLD, INK, IVORY, RED, SLATE, TEAL, TERRA, WOOD};
use crate::crossing::{Activity, Tone};

const GLACIER: [u8; 3] = [218, 235, 232];
const ICE: [u8; 3] = [157, 196, 207];
const SEA: [u8; 3] = [71, 131, 154];

fn coast(s: &mut Scene) {
    fill(
        s,
        &[
            (0., 215.),
            (119., 176.),
            (177., 106.),
            (209., 121.),
            (264., 83.),
            (294., 108.),
            (359., 187.),
            (433., 189.),
            (532., 112.),
            (555., 105.),
            (633., 153.),
            (686., 115.),
            (746., 150.),
            (851., 192.),
            (907., 156.),
            (1000., 216.),
            (1000., 253.),
            (0., 253.),
        ],
        [102, 150, 174],
    );
    fill(
        s,
        &[
            (119., 176.),
            (177., 106.),
            (209., 121.),
            (264., 83.),
            (294., 108.),
            (344., 169.),
            (316., 151.),
            (297., 169.),
            (268., 144.),
            (246., 177.),
            (207., 158.),
            (179., 181.),
            (156., 163.),
        ],
        GLACIER,
    );
    fill(
        s,
        &[
            (475., 160.),
            (532., 112.),
            (555., 105.),
            (633., 153.),
            (686., 115.),
            (746., 150.),
            (801., 173.),
            (738., 171.),
            (681., 155.),
            (633., 181.),
            (559., 145.),
            (524., 170.),
        ],
        GLACIER,
    );
    fill(
        s,
        &[
            (0., 204.),
            (120., 212.),
            (240., 187.),
            (313., 204.),
            (460., 193.),
            (584., 214.),
            (799., 202.),
            (1000., 232.),
            (1000., 330.),
            (0., 330.),
        ],
        SEA,
    );
    for n in 0..32 {
        let x = 41. + (n * 153 % 876) as f32;
        let y = 224. + (n * 17 % 81) as f32;
        s.line((x, y), (x + 19. + (n % 5) as f32 * 9., y), 1.6, ICE);
    }
    for (x, y, w) in [
        (121., 231., 66.),
        (476., 260., 92.),
        (774., 231., 61.),
        (849., 284., 113.),
    ] {
        fill(
            s,
            &[
                (x, y),
                (x + w * 0.25, y - 8.),
                (x + w * 0.81, y - 5.),
                (x + w, y + 2.),
                (x + w * 0.42, y + 7.),
            ],
            GLACIER,
        );
        s.line((x + 8., y + 3.), (x + w - 8., y + 3.), 2., ICE);
    }
    fill(
        s,
        &[
            (0., 257.),
            (139., 255.),
            (214., 235.),
            (301., 243.),
            (420., 276.),
            (500., 304.),
            (658., 315.),
            (754., 305.),
            (1000., 318.),
            (1000., 367.),
            (0., 367.),
        ],
        [106, 119, 129],
    );
    fill(
        s,
        &[
            (0., 277.),
            (154., 273.),
            (251., 255.),
            (358., 274.),
            (471., 306.),
            (521., 331.),
            (666., 342.),
            (666., 364.),
            (0., 364.),
        ],
        [204, 214, 209],
    );
    for n in 0..35 {
        let x = 44. + (n * 167 % 880) as f32;
        let y = 313. + (n * 23 % 49) as f32;
        s.line(
            (x, y),
            (x + 10. + (n % 5) as f32 * 4., y - 3.),
            2.2,
            [114, 140, 146],
        );
    }
}

fn station(s: &mut Scene) {
    for (x, y, w, h) in [
        (94., 244., 118., 56.),
        (225., 211., 238., 94.),
        (494., 254., 108., 56.),
    ] {
        s.rect(x, y, w, h, [165, 69, 74]);
        fill(
            s,
            &[
                (x + w, y),
                (x + w + 25., y - 12.),
                (x + w + 25., y + h - 11.),
                (x + w, y + h),
            ],
            [107, 68, 78],
        );
        fill(
            s,
            &[
                (x - 9., y),
                (x + 13., y - 20.),
                (x + w + 14., y - 20.),
                (x + w + 29., y - 12.),
                (x + w, y + 1.),
            ],
            SLATE,
        );
        for n in 1..(w / 7.) as usize {
            s.rect(x + n as f32 * 7., y + 5., 1.8, h - 6., [196, 104, 101]);
        }
        for n in 0..(w / 36.) as usize {
            let x = x + 11. + n as f32 * 35.;
            s.rect(x, y + 13., 25., 21., DEEP);
            s.rect(x + 3., y + 16., 19., 15., GOLD);
            s.rect(x + 3., y + 16., 19., 4., IVORY);
            s.rect(x + 12., y + 15., 2.5, 17., WOOD);
            if h > 80. {
                s.rect(x, y + 49., 25., 18., DEEP);
                s.rect(x + 3., y + 52., 19., 11., ICE);
            }
        }
        s.rect(x, y + h - 5., w, 6., CREAM);
    }
    for (x, y, h) in [(609., 306., 140.), (701., 316., 118.)] {
        s.line((x - 8., y), (x, y - h), 4., SLATE);
        s.line((x + 8., y), (x, y - h), 4., DEEP);
        for n in 1..6 {
            let f = n as f32 / 6.;
            s.line(
                (x - 8. * f, y - h + h * f),
                (x + 8. * f, y - h + h * f - 8.),
                2.,
                DEEP,
            );
        }
        s.line((x - 21., y - h + 13.), (x + 21., y - h + 13.), 3., DEEP);
        s.line((x - 28., y + 2.), (x, y - h + 22.), 1., SLATE);
        s.line((x + 38., y + 8.), (x, y - h + 23.), 1., SLATE);
        s.circle(x, y - h, 4., RED);
    }
    s.rect(799., 286., 77., 9., SLATE);
    for x in [808., 870.] {
        s.rect(x, 294., 4., 28., WOOD);
    }
    s.line((738., 318.), (921., 323.), 3., DEEP);
    for n in 0..6 {
        let x = 741. + n as f32 * 31.;
        s.rect(x, 305., 3., 30., INK);
        s.rect(x, 305., 3., 8., IVORY);
    }
}

pub(in crate::art) fn polar(
    s: &mut Scene,
    state: Option<&Activity>,
    result: Option<Tone>,
    cursor: usize,
) {
    for y in (0..367).step_by(4) {
        s.rect(
            0.,
            y as f32,
            1000.,
            5.6,
            blend([73, 155, 197], GLACIER, y as f32 / 368.),
        );
    }
    s.circle(851., 75., 36., [202, 226, 228]);
    s.circle(851., 75., 28., IVORY);
    coast(s);
    station(s);
    s.rect(0., 0., 1000., 38., DEEP);
    s.rect(0., 35., 1000., 6., SLATE);
    // Pane mullions and sill, with the colder daylight on the far side.
    for x in [0., 462., 966.] {
        s.rect(x, 36., 34., 329., DEEP);
        s.rect(x + 6., 41., 6., 318., SLATE);
    }
    s.rect(0., 352., 1000., 15., DEEP);
    s.rect(0., 367., 1000., 10., CREAM);
    s.rect(0., 378., 1000., 222., WOOD);
    for y in (406..600).step_by(35) {
        s.rect(0., y as f32, 1000., 2., [140, 81, 79]);
    }

    // The chart printed on the dispatch card, and a location mark.
    fill(
        s,
        &[(66., 427.), (417., 401.), (484., 544.), (114., 566.)],
        DEEP,
    );
    fill(
        s,
        &[(70., 420.), (414., 397.), (476., 534.), (112., 554.)],
        IVORY,
    );
    fill(
        s,
        &[(106., 435.), (270., 422.), (304., 524.), (137., 535.)],
        ICE,
    );
    fill(
        s,
        &[
            (163., 529.),
            (178., 488.),
            (169., 471.),
            (195., 449.),
            (184., 433.),
            (202., 432.),
            (221., 455.),
            (201., 482.),
            (234., 507.),
            (279., 506.),
            (297., 522.),
        ],
        GLACIER,
    );
    s.circle(186., 483., 6., TERRA);
    for y in [442., 463., 485.] {
        s.line((279., y), (389., y - 7.), 3., [120, 107, 110]);
    }
    let located =
        matches!(state, Some(Activity::Dispatch { located: true, .. })) || result.is_some();
    if !located {
        let y = [442., 463., 485.][cursor.min(2)];
        s.rect(275., y - 4., 125., 8., GOLD);
        s.line((279., y), (389., y - 7.), 3., INK);
    }
    if located {
        s.line((288., 444.), (297., 452.), 5., TEAL);
        s.line((297., 452.), (315., 428.), 5., TEAL);
    }
    if result.is_some() {
        s.circle(422., 511., 19., TERRA);
        s.circle(422., 511., 12., GOLD);
    }

    // Desk radio and hand microphone.
    s.rect(526., 382., 290., 108., INK);
    s.rect(533., 388., 276., 93., SLATE);
    s.rect(547., 406., 115., 30., DEEP);
    for n in 0..11 {
        s.rect(
            552. + 10. * n as f32,
            411.,
            2.,
            if n % 2 == 0 { 13. } else { 7. },
            ICE,
        );
    }
    s.rect(593., 406., 4., 24., GOLD);
    for y in [409., 420., 431., 442., 453.] {
        s.rect(730., y, 59., 4., DEEP);
    }
    for (x, r) in [(576., 19.), (633., 14.), (691., 17.)] {
        s.circle(x, 458., r, INK);
        s.circle(x, 458., r - 4., [159, 186, 186]);
        s.line((x, 465. - r), (x, 452.), 3.5, DEEP);
    }
    s.line((765., 379.), (806., 332.), 4., INK);
    s.circle(806., 332., 5., RED);
    s.line((500., 519.), (485., 435.), 5., INK);
    s.circle(482., 427., 16., SLATE);
    s.rect(470., 423., 15., 10., ICE);
    s.rect(480., 517., 43., 10., INK);
    let bell = result == Some(Tone::MessBell) || (located && result.is_none() && cursor == 0);
    let parka = result == Some(Tone::Parka) || (located && result.is_none() && cursor == 1);
    if bell {
        s.circle(690., 534., 43., [167, 116, 84]);
    }
    s.circle(688., 502., 8., GOLD);
    fill(
        s,
        &[(666., 514.), (709., 514.), (719., 548.), (657., 548.)],
        GOLD,
    );
    s.rect(654., 547., 68., 8., CREAM);
    s.circle(689., 558., 8., DEEP);
    if parka {
        s.rect(752., 483., 123., 90., [167, 116, 84]);
    }
    fill(
        s,
        &[
            (784., 495.),
            (833., 486.),
            (875., 550.),
            (762., 568.),
            (752., 527.),
        ],
        [82, 141, 144],
    );
    s.line((799., 497.), (823., 551.), 6., DEEP);
    for n in 0..8 {
        let dx = n as f32 * 3.;
        let dy = n as f32 * 6.5;
        s.line((799. + dx, 500. + dy), (808. + dx, 497. + dy), 2., IVORY);
    }
    s.rect(803., 499., 10., 16., GOLD);
}
