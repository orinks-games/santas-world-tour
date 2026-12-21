//! The roof is her office. A red tally lamp and an illuminated tuning
//! scale replace the private phone lights when the studio takes the feed.
use super::{
    blend, bulbs, cards::oval, frame, star, Color, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL,
};
use crate::desk::{Desk, Lead};

const ICE: Color = [162, 201, 228];
const PLUM: Color = [83, 36, 88];
const PINE: Color = [20, 80, 86];
const COPPER: Color = [176, 88, 50];
const SKIN: Color = [244, 166, 120];

fn sky(s: &mut Scene, air: bool) {
    for i in 0..44 {
        s.rect(
            0.,
            i as f32 * 10.,
            1000.,
            11.,
            blend(
                [11, 22, 58],
                if air { [173, 84, 117] } else { [66, 133, 171] },
                i as f32 / 44.,
            ),
        );
    }
    for i in 0..63 {
        let x = (61 * i + 23) % 998;
        let y = (127 * i + 36) % 295;
        if i % 11 == 0 {
            star(s, x as f32, y as f32, 9.)
        } else {
            s.circle(
                x as f32,
                y as f32,
                if i % 3 == 0 { 2.2 } else { 1.4 },
                IVORY,
            )
        }
    }
    s.circle(135., 133., 55., [253, 202, 126]);
    s.circle(135., 133., 48., IVORY);
    for i in 0..13 {
        let x = 83. * i as f32;
        let y = 224. + ((i * 51) % 110) as f32;
        let c = if i % 2 == 0 {
            [47, 52, 103]
        } else {
            [35, 54, 89]
        };
        s.rect(x, y, 84., 421. - y, c);
        s.rect(x + 7., y - 30., 12., 34., c);
        s.line((x - 3., y), (x + 40., y - 29.), 8., ICE);
        s.line((x + 40., y - 29.), (x + 85., y), 8., IVORY);
        for j in 0..3 {
            s.rect(
                x + 12. + 24. * j as f32,
                y + 21.,
                11.,
                21.,
                if (i + j) % 3 == 0 { GOLD } else { INK },
            );
        }
    }
    bulbs(s, (0., 34.), (350., 24.), 43., 1.);
    bulbs(s, (600., 28.), (1000., 27.), 64., 1.18);
    s.rect(0., 398., 1000., 19., ICE);
    s.rect(0., 409., 1000., 191., [95, 43, 76]);
    for i in 0..9 {
        s.rect(2. + i as f32 * 116., 415., 110., 43., [132, 66, 71]);
    }
    for i in 0..40 {
        oval(s, 25. * i as f32, 399., 21., 9. + (i % 3) as f32, IVORY)
    }
}

fn host(s: &mut Scene, smile: bool) {
    // Wool coat, raised collar and a fair-isle scarf.
    oval(s, 455., 472., 221., 154., PLUM);
    oval(s, 455., 468., 182., 122., CRIMSON);
    s.rect(490., 367., 58., 93., RED);
    for j in 0..4 {
        s.rect(490., 377. + j as f32 * 22., 58., 7., GOLD)
    }
    oval(s, 455., 333., 146., 59., RED);
    for j in 0..7 {
        let x = 373. + j as f32 * 28.;
        s.line((x - 6., 367.), (x, 374.), 4., IVORY);
        s.line((x, 374.), (x + 6., 367.), 4., IVORY);
    }
    // Silvery bun, snow-white fringe and a holly pin.
    s.circle(381., 104., 72., ICE);
    s.circle(380., 93., 62., IVORY);
    oval(s, 453., 211., 150., 143., ICE);
    oval(s, 455., 198., 147., 125., IVORY);
    s.circle(339., 261., 29., SKIN);
    s.circle(577., 261., 29., SKIN);
    oval(s, 457., 231., 117., 120., SKIN);
    oval(s, 463., 229., 111., 112., [255, 196, 145]);
    for (x, y, r) in [
        (350., 172., 40.),
        (387., 150., 44.),
        (429., 127., 41.),
        (475., 112., 34.),
        (510., 125., 36.),
        (548., 150., 38.),
        (571., 184., 28.),
    ] {
        s.circle(x, y, r, IVORY);
    }
    s.line((353., 138.), (296., 119.), 19., PINE);
    s.line((350., 141.), (317., 91.), 16., [37, 133, 92]);
    for x in [327., 350.] {
        s.circle(x, 138., 14., CRIMSON);
        s.circle(x + 3., 133., 10., RED);
    }
    for x in [337., 579.] {
        s.circle(x, 283., 11., GOLD);
        s.circle(x - 2., 281., 5., IVORY);
    }
    for x in [386., 536.] {
        oval(s, x, 271., 27., 14., [241, 128, 105]);
    }
    for (x, y) in [(407., 234.), (515., 234.)] {
        s.circle(x, y, 44., PLUM);
        s.circle(x, y, 38., [255, 217, 170]);
        s.circle(x + 7., y, 10., INK);
        s.circle(x + 10., y - 4., 3., IVORY);
        s.line((x - 30., y - 18.), (x - 20., y - 28.), 5., IVORY);
    }
    s.line((446., 229.), (475., 229.), 8., PLUM);
    s.line((346., 210.), (372., 217.), 9., PLUM);
    s.line((548., 217.), (575., 211.), 9., PLUM);
    s.line((387., 178.), (425., 185.), 8., COPPER);
    s.line((494., 181.), (531., 165.), 8., COPPER);
    oval(s, 463., 259., 17., 12., [224, 118, 83]);
    s.line((440., 298.), (469., 300.), 6., CRIMSON);
    s.line(
        (469., 300.),
        (489., if smile { 284. } else { 294. }),
        6.,
        CRIMSON,
    );
    // One mitten on a pencil.
    s.line((319., 389.), (247., 459.), 67., PLUM);
    s.circle(286., 435., 36., TEAL);
    s.line((251., 352.), (332., 483.), 10., GOLD);
    s.line((247., 345.), (253., 356.), 11., RED);
    s.circle(301., 417., 15., PINE);
}

fn microphone(s: &mut Scene, air: bool) {
    s.rect(634., 337., 14., 153., INK);
    oval(s, 641., 484., 59., 13., INK);
    s.rect(568., 256., 12., 74., COPPER);
    s.rect(704., 256., 12., 74., COPPER);
    s.line((575., 327.), (640., 361.), 14., GOLD);
    s.line((640., 361.), (710., 327.), 14., GOLD);
    for (r, c) in [(55., INK), (49., GOLD), (43., [81, 59, 69])] {
        s.rect(641. - r, 204., 2. * r, 78., c);
        for y in [204., 282.] {
            s.circle(641., y, r, c)
        }
    }
    for j in 0..9 {
        s.rect(608., 185. + j as f32 * 14., 66., 6., [221, 151, 76]);
    }
    s.rect(634., 160., 14., 161., GOLD);
    s.circle(641., 246., 21., INK);
    s.circle(641., 246., 13., if air { RED } else { TEAL });
    s.circle(637., 242., 4., IVORY);
}

fn tuning(s: &mut Scene, air: bool) {
    let glow = if air { [255, 102, 77] } else { TEAL };
    s.rect(737., 108., 218., 120., INK);
    s.rect(744., 115., 204., 106., COPPER);
    s.rect(750., 121., 192., 94., [26, 35, 58]);
    for i in 0..3 {
        let x = 766. + i as f32 * 57. + if i == 2 { 8. } else { 0. };
        let segments = [127, 7, 7][i];
        for (n, (a, b, w, h)) in [
            (0., 0., 34., 6.),
            (28., 0., 6., 30.),
            (28., 26., 6., 30.),
            (0., 50., 34., 6.),
            (0., 26., 6., 30.),
            (0., 0., 6., 30.),
            (0., 25., 34., 6.),
        ]
        .into_iter()
        .enumerate()
        {
            if segments & (1 << n) != 0 {
                s.rect(x + a, 132. + b, w, h, glow);
            }
        }
    }
    s.circle(872., 184., 5., glow);
    for i in 0..17 {
        s.rect(
            767. + i as f32 * 10.,
            198.,
            5.,
            7.,
            if i % 3 == 0 { glow } else { IVORY },
        );
    }
}

pub(crate) fn draw(s: &mut Scene, d: Desk, choice: usize) {
    let air = d.on_air();
    sky(s, air);
    tuning(s, air);
    host(s, matches!(d, Desk::Envelope(_) | Desk::LastWord(_)));
    s.rect(0., 459., 1000., 141., [128, 65, 59]);
    for y in [468., 515., 570.] {
        s.rect(0., y, 1000., 5., [92, 44, 60]);
    }
    microphone(s, air);
    // A pail within reach, even when the microphone is live.
    s.rect(67., 359., 157., 147., PINE);
    oval(s, 145., 506., 78., 18., PINE);
    oval(s, 145., 358., 94., 22., TEAL);
    for (x, y) in [(149., 296.), (102., 327.), (185., 327.), (142., 336.)] {
        s.circle(x, y, 36., ICE);
        s.circle(x - 3., y - 6., 31., IVORY);
    }
    s.rect(61., 355., 170., 12., TEAL);
    s.line((64., 378.), (143., 431.), 6., GOLD);
    s.line((143., 431.), (225., 378.), 6., GOLD);
    star(s, 145., 463., 17.);
    // Santa's cuttings. The wax seal follows the selected lead.
    let alt = match d {
        Desk::Credit(_) => choice == 1,
        Desk::Filed(b) | Desk::Envelope(b) | Desk::Report(b) | Desk::Update(b) | Desk::LastWord(b) => b.second,
        Desk::Brakes => false,
    };
    for (x, second) in [(278., false), (426., true)] {
        let y = if alt == second { 470. } else { 490. };
        s.rect(x, y, 133., 76., if alt == second { IVORY } else { ICE });
        s.line((x, y), (x + 65., y + 42.), 3., COPPER);
        s.line((x + 65., y + 42.), (x + 132., y), 3., COPPER);
        if alt == second {
            s.circle(x + 65., y + 41., 15., RED);
            star(s, x + 65., y + 41., 8.)
        }
    }
    let choir = matches!(d, Desk::Credit(Lead::Deck | Lead::Quay))
        || matches!(d,Desk::Filed(b)|Desk::Envelope(b)|Desk::Report(b)|Desk::Update(b)|Desk::LastWord(b) if matches!(b.lead,Lead::Deck|Lead::Quay));
    if choir {
        for i in 0..3 {
            let x = 766. + 61. * i as f32;
            let y = if i == 1 { 361. } else { 411. };
            oval(s, x, y, 18., 13., GOLD);
            s.rect(x + 12., y - 70., 6., 70., GOLD);
            s.line((x + 12., y - 69.), (x + 39., y - 59.), 9., GOLD)
        }
    } else {
        s.rect(763., 327., 162., 153., CRIMSON);
        s.rect(750., 316., 189., 41., RED);
        s.rect(830., 315., 23., 166., GOLD);
        for x in [810., 877.] {
            oval(s, x, 298., 34., 18., GOLD);
            oval(s, x, 301., 21., 9., INK);
        }
        s.circle(843., 310., 17., GOLD);
    }
    s.rect(699., 488., 256., 74., INK);
    for j in 0..14 {
        let h = if air {
            14. + ((j * 29) % 40) as f32
        } else if j == 3 || j == 5 {
            31.
        } else {
            7.
        };
        s.rect(
            717. + j as f32 * 16.,
            525. - h / 2.,
            9.,
            h,
            if air { RED } else { TEAL },
        )
    }
    frame(s)
}
