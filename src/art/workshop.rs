//! Brass lantern, route board and toy bench, drawn in the card's coordinates.
use super::{blend, bulbs, cards, frame, star, Color, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL};
use crate::{
    crossing::{Echo, Tone},
    Page, Run,
};

const WOOD: Color = [112, 60, 57];
const HONEY: Color = [200, 115, 66];
const SPRUCE: Color = [15, 91, 86];
fn glass(signal: Option<Echo>) -> Color {
    match signal {
        None => [69, 77, 92],
        Some(Echo::Song(_)) => [238, 110, 164],
        Some(Echo::Sound(Tone::Whistle | Tone::Bird | Tone::Fiddle | Tone::Harbour)) => TEAL,
        _ => GOLD,
    }
}

fn lantern(s: &mut Scene, x: f32, y: f32, k: f32, signal: Option<Echo>) {
    let glow = glass(signal);
    let rect = |s: &mut Scene, a: f32, b: f32, w: f32, h: f32, c: Color| {
        s.rect(x + a * k, y + b * k, w * k, h * k, c)
    };
    s.circle(x, y - 107. * k, 37. * k, INK);
    s.circle(x, y - 107. * k, 28. * k, HONEY);
    s.circle(x, y - 107. * k, 21. * k, WOOD);
    for side in [-1., 1.] {
        let p = x + side * 66. * k;
        s.line((p, y - 75. * k), (p, y + 85. * k), 13. * k, INK);
        s.line((p, y - 75. * k), (p, y + 85. * k), 5. * k, GOLD);
    }
    for i in 0..14 {
        let d = i as f32 * 3.4;
        rect(
            s,
            -29. - d,
            -103. + i as f32 * 2.3,
            58. + 2. * d,
            4.,
            if i < 10 { CRIMSON } else { RED },
        );
    }
    rect(s, -87., -78., 174., 12., GOLD);
    rect(s, -59., -65., 118., 143., INK);
    rect(s, -51., -59., 102., 130., glow);
    for side in [-1., 1.] {
        s.line(
            (x + 46. * k * side, y - 56. * k),
            (x - 46. * k * side, y + 69. * k),
            5. * k,
            INK,
        );
    }
    s.circle(x, y + 6. * k, 36. * k, INK);
    s.circle(x, y + 6. * k, 31. * k, glow);
    if signal.is_some() {
        star(s, x, y + 6. * k, 21. * k);
        rect(s, -46., -42., 5., 57., IVORY);
    }
    rect(s, -71., 74., 142., 16., CRIMSON);
    rect(s, -84., 88., 168., 13., INK);
    rect(s, -82., 85., 164., 6., HONEY);
}

pub(crate) fn workshop(s: &mut Scene, shelf: usize, signal: Option<Echo>) {
    s.rect(0., 0., 1000., 600., WOOD);
    for i in 0..14 {
        let x = 74. * i as f32;
        s.rect(
            x,
            0.,
            69.,
            440.,
            blend(WOOD, HONEY, 0.12 + (i % 3) as f32 * 0.08),
        );
        s.line((x + 9., 31.), (x + 9., 381.), 3., WOOD);
    }
    // Frosted panes looking out onto the polar sky.
    s.rect(266., 38., 463., 317., INK);
    s.rect(276., 48., 443., 297., GOLD);
    for i in 0..40 {
        s.rect(
            288.,
            56. + i as f32 * 7.,
            420.,
            8.,
            blend([24, 35, 82], [42, 151, 158], i as f32 / 40.),
        );
    }
    for i in 0..53 {
        let x = 300. + (i * 107 % 389) as f32;
        let y = 74. + (i * 41 % 243) as f32;
        if i % 11 == 0 {
            star(s, x, y, 7.)
        } else {
            s.circle(x, y, 2., IVORY)
        }
    }
    s.circle(615., 125., 39., IVORY);
    for x in [290., 402., 516., 630.] {
        for j in 0..9 {
            let w = 8. + j as f32 * 5.;
            s.rect(x + 35. - w, 216. + j as f32 * 12., w * 2., 16., SPRUCE);
        }
    }
    s.rect(288., 309., 420., 28., IVORY);
    s.rect(491., 56., 14., 287., WOOD);
    s.rect(288., 183., 420., 13., WOOD);
    for x in [43., 759.] {
        s.rect(x, 74., 196., 253., INK);
        for y in [193., 316.] {
            s.rect(x - 10., y, 216., 14., HONEY);
            s.rect(x - 10., y + 13., 216., 9., WOOD);
        }
        for i in 0..4 {
            let px = x + 21. + 39. * i as f32;
            let h = 72. + (i * 17 % 26) as f32;
            s.rect(px, 315. - h, 32., h, [RED, SPRUCE, HONEY, CRIMSON][i]);
            s.rect(px + 5., 306. - h, 22., 4., GOLD);
            s.rect(px + 5., 295., 22., 6., GOLD);
        }
        cards::horse(s, x + 94., 152., if x < 200. { IVORY } else { TEAL });
    }
    bulbs(s, (12., 16.), (500., 38.), 51., 1.6);
    bulbs(s, (500., 38.), (987., 16.), 51., 1.6);
    for j in 0..5 {
        s.rect(0., 360. + j as f32 * 48., 1000., 50., WOOD);
        s.rect(0., 360. + j as f32 * 48., 1000., 44., HONEY);
    }
    let x = if shelf == 4 { 401. } else { 509. };
    s.rect(x - 232., 335., 464., 203., INK);
    for i in 0..4 {
        let t = x - 226. + 113. * i as f32;
        s.rect(
            t,
            329.,
            113.,
            201.,
            if i % 2 == 0 { IVORY } else { [248, 211, 155] },
        );
        for j in 0..12 {
            s.circle(
                t + 9. + (j * 17 % 94) as f32,
                345. + (i * 45 + j * 13 % 31) as f32,
                5.,
                TEAL,
            );
        }
    }
    let mut last = (x - 180., 435.);
    for (dx, dy) in [
        (-180., 435.),
        (-78., 375.),
        (14., 412.),
        (100., 474.),
        (185., 359.),
    ] {
        s.line(last, (x + dx, dy), 5., CRIMSON);
        s.circle(x + dx, dy, 13., RED);
        s.circle(x + dx, dy, 6., IVORY);
        last = (x + dx, dy);
    }
    cards::envelope(s);
    let (x, k) = if shelf == 4 {
        (751., 1.54)
    } else {
        (858., 0.92)
    };
    cards::oval(s, x, 507., 131., 19., WOOD);
    lantern(s, x, 503. - k * 100., k, signal);
    if shelf == 4 && signal.is_some() {
        cards::note(s, 916., 277., IVORY)
    }
    frame(s);
}

pub(crate) fn lamp(s: &mut Scene, r: &Run, signal: Echo, reduced: bool) {
    if !matches!(
        r.page,
        Page::Road | Page::Flight | Page::Approach | Page::Runway
    ) {
        return;
    }
    let airborne = matches!(r.page, Page::Flight | Page::Approach);
    let y = if airborne {
        336. + if reduced {
            0.
        } else {
            (r.elapsed as f32 * 3.).sin() * 3.
        }
    } else {
        425.
    };
    s.line((617., y + 21.), (661., y + 21.), 7., INK);
    lantern(s, 667., y - 5., 0.29, Some(signal));
    if r.page == Page::Approach {
        star(s, 665., y - 59., 15.);
        cards::note(s, 725., y - 29., IVORY);
        for d in [-1., 1.] {
            s.line(
                (667. + 33. * d, y - 26.),
                (667. + 47. * d, y - 39.),
                6.,
                GOLD,
            );
        }
    }
}
