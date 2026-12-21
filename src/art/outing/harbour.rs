//! The pocket scene reverses the scale of the quay. The lighthouse stays
//! dark until Wicket aims the mirror. Wicket is always in the chandelier.
use super::*;
const SLATE: Color = [57, 72, 101];
const CYAN: Color = [85, 165, 180];

fn light(s: &mut Scene, x: f32, y: f32, k: f32, on: bool) {
    for j in 0..30 {
        let w = (28. - 0.41 * j as f32) * k;
        s.rect(
            x - w,
            y - (j + 1) as f32 * 4. * k,
            2. * w,
            4.5 * k,
            if (j / 6) % 2 == 1 { RED } else { IVORY },
        );
    }
    s.rect(x - 23. * k, y - 128. * k, 46. * k, 10. * k, INK);
    s.rect(x - 17. * k, y - 153. * k, 34. * k, 26. * k, INK);
    s.rect(
        x - 12. * k,
        y - 149. * k,
        24. * k,
        19. * k,
        if on { GOLD } else { SLATE },
    );
    peak(s, x, y - 176. * k, 26. * k, 24. * k, CRIMSON);
    if on {
        star(s, x, y - 139. * k, 13. * k)
    }
    s.rect(x - 6. * k, y - 22. * k, 12. * k, 22. * k, INK);
}
fn boat(s: &mut Scene, x: f32, y: f32, k: f32, t: f32) {
    let y = y + 5. * k * (2. * t).sin();
    for i in 0..14 {
        let w = (64. - i as f32 * 1.7) * k;
        s.rect(
            x - w,
            y + i as f32 * 1.8 * k,
            w * 2.,
            2.1 * k,
            if i < 3 { GOLD } else { CRIMSON },
        );
    }
    let tilt = 6. * k * (2. * t).sin();
    s.line((x, y), (x + tilt, y - 115. * k), 6. * k, IVORY);
    for i in 0..24 {
        let u = i as f32 / 24.;
        s.rect(
            x + tilt * (1. - u) + 6. * k,
            y - (100. - 87. * u) * k,
            46. * u * k,
            4. * k,
            IVORY,
        );
    }
    s.line(
        (x + tilt, y - 75. * k),
        (x + tilt - 19. * k, y - 75. * k),
        4. * k,
        INK,
    );
    let bx = x - 15. * k + tilt * 1.8;
    s.line(
        (x - 15. * k + tilt, y - 75. * k),
        (bx, y - 57. * k),
        3. * k,
        GOLD,
    );
    s.circle(bx, y - 54. * k, 9. * k, GOLD);
    s.rect(bx - 12. * k, y - 53. * k, 24. * k, 5. * k, GOLD);
    s.line(
        (x - 74. * k, y + 27. * k),
        (x + 71. * k, y + 27. * k),
        4. * k,
        ICE,
    );
}
fn crane(s: &mut Scene, x: f32, y: f32, k: f32, t: f32) {
    s.rect(x - 58. * k, y - 137. * k, 17. * k, 137. * k, HONEY);
    s.line(
        (x - 50. * k, y - 92. * k),
        (x + 16. * k, y - 145. * k),
        9. * k,
        GOLD,
    );
    s.rect(x - 74. * k, y - 151. * k, 141. * k, 11. * k, GOLD);
    for (dx, dy) in [(-50., -90.), (50., -144.)] {
        s.circle(x + dx * k, y + dy * k, 14. * k, INK);
        s.circle(x + dx * k, y + dy * k, 8. * k, HONEY);
    }
    let b = y - (49. + 24. * (1.7 * t).sin()) * k;
    s.line((x + 50. * k, y - 145. * k), (x + 50. * k, b), 4. * k, IVORY);
    s.rect(x + 21. * k, b - 21. * k, 58. * k, 39. * k, OAK);
    for i in 0..3 {
        s.circle(
            x + (32. + i as f32 * 17.) * k,
            b - 20. * k,
            9. * k,
            [255, 137, 33],
        );
    }
    s.rect(x + 18. * k, b - 12. * k, 64. * k, 9. * k, HONEY);
    s.rect(x + 18. * k, b + 6. * k, 64. * k, 9. * k, HONEY);
}
fn inn(s: &mut Scene, x: f32, y: f32, k: f32, t: f32) {
    s.rect(x - 72. * k, y - 99. * k, 144. * k, 102. * k, OAK);
    peak(s, x, y - 152. * k, 93. * k, 57. * k, INK);
    s.rect(x - 82. * k, y - 102. * k, 164. * k, 9. * k, RED);
    for dx in [-52., 52.] {
        s.rect(x + (dx - 12.) * k, y - 71. * k, 25. * k, 41. * k, GOLD);
        s.rect(x + (dx - 2.) * k, y - 71. * k, 4. * k, 41. * k, CRIMSON);
        s.rect(x + (dx - 12.) * k, y - 54. * k, 25. * k, 4. * k, CRIMSON);
    }
    s.rect(x - 22. * k, y - 66. * k, 44. * k, 66. * k, IVORY);
    let d = (23. + 17. * (2. * t).sin()) * k;
    s.rect(x - 22. * k, y - 66. * k, d, 66. * k, GREEN);
    s.circle(x - 26. * k + d, y - 34. * k, 3.6 * k, GOLD);
    s.circle(x, y - 110. * k, 15. * k, GREEN);
    s.circle(x, y - 110. * k, 9. * k, RED);
    star(s, x, y - 110. * k, 5. * k);
}
fn harbour(s: &mut Scene, v: &View) {
    sky(s, v.t, London, None);
    // Slate roofs, chimneys, a row of lit windows and the shipyard.
    for j in 0..22 {
        let x = 20. + j as f32 * 46.;
        let y = 196. + (j * 117 % 52) as f32;
        s.rect(x - 25., y, 51., 311. - y, SLATE);
        s.rect(x + 10., y - 29., 8., 37., INK);
        peak(s, x, y - 33., 29., 35., INK);
        for i in 0..3 {
            s.rect(
                x - 16. + 13. * i as f32,
                y + 6.,
                7.,
                14.,
                if i == j % 3 { GOLD } else { INK },
            );
        }
    }
    light(s, 847., 296., 1.45, true);
    for i in 0..4 {
        let x = 140. + (v.t * 11. + i as f32 * 107.) % 493.;
        let y = 69. + (38 * i % 61) as f32 + 6. * (v.t + i as f32).sin();
        for d in [-1., 1.] {
            s.line((x, y), (x + 12. * d, y - 8.), 3., IVORY);
            s.line((x + 12. * d, y - 8.), (x + 21. * d, y - 6.), 2., IVORY);
        }
    }
    ocean(s, v.t);
    s.rect(0., 329., 516., 42., SLATE);
    s.rect(0., 326., 522., 8., IVORY);
    for i in 0..7 {
        let x = 440. + i as f32 * 33.;
        let y = 366. + i as f32 * 19.;
        s.rect(0., y, x, 25., SLATE);
        s.rect(0., y, x, 6., CYAN);
        s.rect(x - 58., y + 7., 56., 10., INK);
    }
    inn(s, 144., 335., 1.41, v.t);
    crane(s, 386., 330., 1.32, v.t);
    boat(s, 762., 424., 1.43, v.t);
    for i in 0..70 {
        s.circle(
            (i * 173 % 530) as f32,
            501. + (i * 57 % 88) as f32,
            10. + (i % 6) as f32,
            [INK, SLATE, PURPLE, CYAN][i % 4],
        );
    }
    if v.step() == 0 {
        // Chart and brass compass at the edge of London's water.
        s.rect(72., 393., 335., 156., IVORY);
        for x in [71., 407.] {
            s.line((x, 391.), (x, 552.), 19., GOLD)
        }
        for i in 0..12 {
            s.circle(
                110. + i as f32 * 21.,
                476. + 31. * (i as f32 * 0.54).sin(),
                4.,
                CRIMSON,
            )
        }
        s.circle(391., 465., 66., OAK);
        s.circle(391., 465., 58., GOLD);
        s.circle(391., 465., 49., INK);
        s.line((367., 490.), (408., 438.), 10., IVORY);
        s.line((390., 460.), (414., 432.), 10., RED);
        star(s, 390., 460., 9.);
    } else if v.step() == 1 {
        for (i, x, y) in [(0, 759., 225.), (1, 375., 101.), (2, 144., 93.)] {
            v.focus(s, i, x, y)
        }
    } else {
        s.rect(25., 375., 540., 190., INK);
        s.rect(34., 384., 522., 172., OAK);
        let m = selected(v);
        if v.step() == 2 {
            for (i, x) in [116., 293., 470.].into_iter().enumerate() {
                let hinge = matches!(m, Model::Door | Model::Crane) && i == 0;
                let curved = m != Model::Door && i == 1;
                if hinge {
                    for d in [-1., 1.] {
                        s.rect(x + 27. * d - 25., 454., 49., 71., GOLD);
                        s.circle(x + 28. * d, 484., 5., INK);
                    }
                    s.rect(x - 6., 445., 12., 88., HONEY)
                } else if curved {
                    s.circle(x, 475., 56., HONEY);
                    s.rect(x - 57., 415., 114., 61., OAK);
                    s.line((x - 51., 475.), (x + 51., 475.), 8., GOLD)
                } else if i == 0 || matches!(m, Model::Door) && i == 2 {
                    s.rect(x - 44., 450., 88., 79., HONEY);
                    s.rect(x - 44., 448., 88., 15., GOLD)
                } else {
                    s.rect(x - 36., 459., 72., 58., GOLD);
                    for d in [-1., 1.] {
                        s.rect(x + d * 41. - 7., 441., 14., 93., HONEY)
                    }
                    for j in 0..7 {
                        s.rect(x - 30. + j as f32 * 10., 459., 4., 58., OAK)
                    }
                }
                v.focus(s, i, x, 419.);
            }
        } else {
            box_scene(s, 286., 510., 0.77, m, v.t, false)
        }
    }
}
fn selected(v: &View) -> Model {
    if let Some(Card::Harbour(m)) = v.card {
        return m;
    }
    match v.pick(1) {
        Some(1) => Model::Crane,
        Some(2) => Model::Door,
        _ => Model::Skiff,
    }
}
pub(in crate::art) fn model(s: &mut Scene, x: f32, y: f32, k: f32, m: Model, t: f32) {
    box_scene(s, x, y, k, m, t, true)
}
fn box_scene(s: &mut Scene, x: f32, y: f32, k: f32, m: Model, t: f32, on: bool) {
    s.rect(x - 225. * k, y - 16. * k, 450. * k, 66. * k, OAK);
    s.rect(x - 230. * k, y - 21. * k, 460. * k, 52. * k, HONEY);
    s.rect(x - 222. * k, y - 14. * k, 444. * k, 36. * k, [41, 100, 131]);
    for i in 0..12 {
        s.rect(x + (-207. + i as f32 * 35.) * k, y, 20. * k, 3. * k, ICE)
    }
    for d in [-1., 1.] {
        s.rect(
            x + (d * 184. - 12.) * k,
            y - 21. * k,
            24. * k,
            67. * k,
            GOLD,
        )
    }
    s.rect(x - 20. * k, y + 7. * k, 40. * k, 25. * k, GOLD);
    s.circle(x, y + 18. * k, 6. * k, INK);
    light(s, x + 140. * k, y - 13. * k, k, on);
    if on {
        for i in 0..14 {
            let u = i as f32 / 14.;
            s.line(
                (x + 140. * k, y - 150. * k),
                (x + (-70. + 75. * u) * k, y - 19. * k),
                3. * k,
                [251, 189, 92],
            );
        }
    }
    match m {
        Model::Skiff => boat(s, x - 83. * k, y - 34. * k, k, t),
        Model::Crane => crane(s, x - 77. * k, y - 19. * k, k, t),
        Model::Door => inn(s, x - 97. * k, y - 20. * k, k, t),
    }
}

fn cat(s: &mut Scene, x: f32, y: f32) {
    let fur = [212, 111, 46];
    s.line((x + 17., y + 19.), (x + 76., y - 25.), 18., fur);
    s.line((x + 76., y - 25.), (x + 71., y - 52.), 17., IVORY);
    oval(s, x + 17., y + 15., 47., 35., fur);
    oval(s, x - 9., y + 30., 32., 17., IVORY);
    for d in [-1., 1.] {
        peak(s, x - 19. + 19. * d, y - 47., 13., 29., fur)
    }
    s.circle(x - 19., y - 11., 32., fur);
    for d in [-1., 1.] {
        s.circle(x - 19. + d * 12., y - 13., 5., INK);
        s.line(
            (x - 19. + d * 18., y + 4.),
            (x - 19. + d * 42., y),
            2.,
            IVORY,
        );
    }
    s.circle(x - 19., y - 1., 4., CRIMSON)
}
fn parlor(s: &mut Scene, v: &View) {
    let t = v.t;
    let on = v.step() >= 7 || v.step() == 6 && v.set(0) == 1 && v.set(1) == 2;
    let wall = [69, 37, 69];
    s.rect(0., 0., 1000., 600., wall);
    for j in 0..25 {
        s.rect(j as f32 * 41., 0., 12., 451., [82, 46, 71])
    }
    // An arched snowy window, the kitchen door, stairs out of sight.
    for (r, c) in [(111., OAK), (100., HONEY), (92., INK)] {
        s.circle(144., 179., r, c);
        s.rect(144. - r, 179., r * 2., 200., c);
    }
    for i in 0..56 {
        let x = 66. + (i * 71 % 156) as f32;
        let y = 131. + (i as f32 * 37. + t * 15.) % 237.;
        s.circle(x, y, 1.8 + (i % 2) as f32, IVORY)
    }
    s.rect(140., 85., 8., 290., OAK);
    s.rect(51., 182., 185., 11., OAK);
    s.rect(51., 267., 185., 10., OAK);
    s.rect(0., 400., 1000., 200., [46, 26, 48]);
    for i in 0..10 {
        let x = 698. + i as f32 * 31.;
        let y = 400. - i as f32 * 31.;
        s.rect(x, y, 1000. - x, 403. - y, OAK);
        s.rect(x - 5., y, 1005. - x, 7., HONEY);
        s.rect(x + 6., y - 75., 7., 75., HONEY);
    }
    s.line((703., 326.), (988., 41.), 13., GOLD);
    oval(s, 874., 254., 41., 8., IVORY);
    oval(s, 874., 245., 30., 12., HONEY);
    star(s, 874., 240., 8.);
    // Wicket's light stays in the fitting, including on the final card.
    for i in 0..4 {
        s.circle(486., 12. + 14. * i as f32, 9., GOLD);
        s.circle(486., 12. + 14. * i as f32, 5., wall)
    }
    for i in 0..6 {
        let d = (i as f32 - 2.5) * 54.;
        let y = 145. - d.abs() * 0.25;
        s.line((486., 54.), (486. + d, y), 6., HONEY);
        s.line((486., 168.), (486. + d, y), 9., GOLD);
        s.circle(486. + d, y, 10., GOLD);
        s.line((486. + d, y), (486. + d, y - 32.), 10., IVORY);
        s.line((486. + d, y + 4.), (486. + d, y + 44.), 2., ICE);
        s.circle(486. + d, y + 41., 7., ICE);
    }
    for (r, c) in [
        (57., [144, 64, 57]),
        (42., HONEY),
        (32., GOLD),
        (23., IVORY),
    ] {
        s.circle(486., 148., r + 1.8 * (2. * t).sin(), c)
    }
    star(s, 486., 148., 17.);
    for i in 0..11 {
        let x = 278. + 41. * i as f32;
        s.rect(x, 248. + 16. * (i % 2) as f32, 17., 11., [120, 63, 69]);
    }
    s.rect(267., 452., 477., 122., OAK);
    s.rect(238., 449., 531., 24., HONEY);
    for i in 0..7 {
        s.circle(320. + 60. * i as f32, 534., 8., GOLD)
    }
    if v.step() == 4 {
        box_tied(s, 480., 448., 2.16, CRIMSON);
        s.rect(536., 330., 126., 85., IVORY);
        for j in 0..4 {
            s.rect(549., 346. + j as f32 * 12., 85. - j as f32 * 9., 3., OAK)
        }
    } else {
        if v.step() >= 6 {
            let lit = on || v.set(0) == 1;
            let x = if lit { 365. } else { 284. };
            if lit {
                s.line((486., 186.), (x, 269.), 5., GOLD);
                s.line((x, 269.), (634., 263.), 6., IVORY);
            }
            s.line((x - 28., 250.), (x + 21., 292.), 13., ICE);
        }
        box_scene(
            s,
            493.,
            410.,
            1.01,
            selected(v),
            if v.step() >= 9 { t } else { 0. },
            on,
        );
    }
    fir(s, 158., 423., 1.04);
    s.rect(804., 430., 153., 15., HONEY);
    s.rect(911., 351., 41., 85., OAK);
    for x in [807., 935.] {
        s.rect(x, 440., 18., 105., OAK)
    }
    if v.step() >= 7 {
        oval(s, 826., 548., 62., 11., IVORY);
        cat(s, 871., 480.);
        if v.step() >= 8 {
            s.circle(811., 539., 10., GOLD);
            s.circle(811., 539., 5., IVORY);
            s.rect(818., 535., 32., 8., GOLD);
        }
        for i in 0..5 {
            let x = 73. + i as f32 * 34.;
            let y = 536. - (i % 2) as f32 * 33.;
            s.circle(x, y, 7., IVORY);
            for j in 0..3 {
                s.circle(x + 9., y - 8. + j as f32 * 7., 2.8, IVORY)
            }
        }
        if v.step() == 7 {
            for (i, x, y) in [(0, 155., 468.), (1, 872., 214.), (2, 869., 404.)] {
                v.focus(s, i, x, y)
            }
        }
    }
    if v.step() >= 8 {
        // The visible, rotating brass flywheels of the cellar Echo.
        s.rect(44., 365., 194., 123., OAK);
        s.rect(53., 374., 176., 106., INK);
        for x in [99., 182.] {
            s.circle(x, 414., 34., HONEY);
            s.circle(x, 414., 27., OAK);
            for i in 0..3 {
                let angle = i as f32 * TAU / 3. + if v.step() == 9 { 1.12 * t } else { 0. };
                s.circle(x + angle.cos() * 16., 414. + angle.sin() * 16., 8., INK);
            }
            s.circle(x, 414., 5., IVORY)
        }
        for j in 0..11 {
            s.rect(
                68. + j as f32 * 14.,
                457.,
                7.,
                9.,
                if on && j < 7 { TEAL } else { HONEY },
            )
        }
    }
}
pub(super) fn paint(s: &mut Scene, v: &View) {
    if v.step() < 4 {
        harbour(s, v)
    } else {
        parlor(s, v)
    }
}
