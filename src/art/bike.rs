use super::{star, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL};

/// Rear view, from the pillion luggage rack to the tip of the hat.
pub fn santa(s: &mut Scene, lift: f32, t: f32, rails: [f32; 2], spring: f32) {
    let deployed = rails[0].min(rails[1]);
    let y = 425. + spring - lift * 89. + (t * 3.).sin() * lift * 3.;
    let metal = [116, 140, 166];
    let leather = [65, 39, 57];
    let edge = [242, 137, 83];
    if lift < 0.22 {
        for j in 0..15 {
            let w = (j as f32 * 0.22).sin() * 141.;
            s.rect(500. - w, 546. + j as f32 * 2., 2. * w, 2.5, INK);
        }
    }
    // Swing the runners outward as the wheel retracts.
    let wheel = y + 106. - 54. * deployed;
    s.rect(465., y + 39., 70., wheel - y - 11., INK);
    s.circle(500., wheel, 35., INK);
    for j in 0..5 {
        let p = wheel + 19. - j as f32 * 12.;
        for side in [-1., 1.] {
            s.line((500., p), (500. + side * 25., p - 8.), 5., [45, 47, 72]);
        }
    }
    for (side, deployed) in [-1., 1.].into_iter().zip(rails) {
        let dx = |x: f32| 500. + side * x;
        let rx = dx(79. + deployed * 65.);
        let ry = y + 73. + 32. * deployed;
        s.line((dx(61.), y + 28.), (rx, ry), 18., metal);
        s.line((dx(59.), y + 35.), (rx, ry), 6., IVORY);
        s.line((rx, y + 34.), (rx, ry), 14., GOLD);
        s.line((rx, ry), (rx + side * 28., ry - 13.), 13., GOLD);
        s.circle(rx + side * 29., ry - 15., 8., IVORY);
        if deployed > 0.6 {
            for j in 0..5 {
                let a = (j as f32 * 0.2 + t * 0.81) % 1.;
                star(s, rx + side * a * 54., ry + a * 94., (1. - a) * 7. + 1.);
            }
        }
        s.line((dx(31.), y + 1.), (dx(112.), y - 90.), 16., metal);
        s.line((dx(88.), y - 77.), (dx(134.), y - 78.), 15., INK);
        s.line((dx(123.), y - 78.), (dx(135.), y - 119.), 6., GOLD);
        s.circle(dx(135.), y - 121., 16., INK);
        s.circle(dx(135.), y - 121., 12., TEAL);
        s.circle(dx(139.), y - 125., 4., IVORY);
        s.rect(dx(86.) - 20., y + 21., 40., 56., leather);
        s.circle(dx(86.), y + 79., 20., INK);
        s.circle(dx(86.), y + 79., 16., metal);
        s.circle(dx(86.), y + 79., 11., INK);
        s.line((dx(44.), y - 103.), (dx(88.), y - 59.), 42., CRIMSON);
        s.line((dx(88.), y - 59.), (dx(109.), y - 75.), 34., IVORY);
        s.circle(dx(114.), y - 76., 16., leather);
    }
    // Fur coat, belt and collar.
    s.circle(500., y - 70., 74., CRIMSON);
    s.circle(492., y - 72., 64., RED);
    s.rect(427., y - 46., 146., 20., leather);
    s.rect(482., y - 50., 36., 27., GOLD);
    s.rect(488., y - 44., 24., 15., leather);
    for j in 0..7 {
        s.circle(440. + j as f32 * 20., y - 13., 14., IVORY);
    }
    s.circle(500., y - 146., 51., [237, 202, 167]);
    for j in 0..7 {
        let a = j as f32 * 0.5;
        s.circle(500. + 44. * a.cos(), y - 153. + 39. * a.sin(), 19., IVORY);
    }
    s.line((449., y - 113.), (546., y - 113.), 19., [23, 122, 112]);
    s.line((532., y - 113.), (588., y - 130.), 17., TEAL);
    s.line(
        (584., y - 130.),
        (632., y - 138. + 6. * (t * 4.).sin()),
        16.,
        TEAL,
    );
    s.rect(603., y - 143. + 3. * (t * 4.).sin(), 7., 18., IVORY);
    // Cap and pompom.
    s.circle(500., y - 184., 48., CRIMSON);
    s.circle(489., y - 184., 41., RED);
    s.line((490., y - 209.), (429., y - 188.), 29., RED);
    s.line((461., y - 165.), (543., y - 165.), 26., IVORY);
    s.circle(456., y - 165., 14., IVORY);
    s.circle(544., y - 165., 14., IVORY);
    s.rect(465., y - 166., 70., 26., IVORY);
    s.circle(424., y - 183., 16., IVORY);
    // Panniers and parcels.
    s.rect(380., y + 5., 240., 33., INK);
    for d in [-1., 1.] {
        let x = 500. + d * 91.;
        let c = if d < 0. { TEAL } else { GOLD };
        s.rect(x - 30., y - 36., 60., 56., c);
        s.rect(x - 6., y - 36., 12., 56., CRIMSON);
        s.rect(x - 34., y - 37., 68., 10., IVORY);
        for j in [-1., 1.] {
            s.circle(x + 9. * j, y - 43., 10., CRIMSON);
            s.circle(x + 10. * j, y - 44., 5., GOLD);
        }
        s.rect(x - 36., y + 11., 72., 44., leather);
        s.rect(x - 36., y + 11., 72., 11., edge);
        s.rect(x - 6., y + 16., 12., 14., GOLD);
    }
    s.rect(445., y + 1., 110., 58., CRIMSON);
    s.rect(454., y + 6., 92., 43., RED);
    s.rect(463., y + 12., 74., 24., GOLD);
    s.rect(473., y + 18., 54., 12., IVORY);
    s.line((444., y + 54.), (556., y + 54.), 6., metal);
}
