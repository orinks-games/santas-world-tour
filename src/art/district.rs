//! Landmarks kept on either side of the rider's silhouette.
use super::{bulbs, star, City, Color, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL};

pub(super) fn peak(s: &mut Scene, x: f32, y: f32, half: f32, h: f32, c: Color) {
    for i in 0..28 {
        let u = (i + 1) as f32 / 28.;
        s.rect(
            x - half * u,
            y + u * h - h / 28.,
            half * 2. * u,
            h / 28. + 1.,
            c,
        );
    }
}
fn tower(s: &mut Scene, x: f32, y: f32, w: f32, c: Color) {
    s.rect(x - w / 2., y, w, 316. - y, c);
    s.rect(x - w * 0.6, y, w * 1.2, 7., GOLD);
    for j in 0..((294. - y) / 21.) as i32 {
        for dx in [-0.25, 0., 0.25] {
            s.rect(x + dx * w - 3., y + 13. + j as f32 * 21., 6., 11., GOLD);
        }
    }
}
pub(super) fn palm(s: &mut Scene, x: f32, y: f32) {
    s.line((x - 30., 323.), (x, y), 13., INK);
    for sign in [-1., 1.] {
        for i in 0..3 {
            let tip = (x + sign * (52. + 18. * i as f32), y - 49. + 43. * i as f32);
            let mid = ((x + tip.0) * 0.5, tip.1 - 17.);
            s.line((x, y), mid, 16., [26, 86, 87]);
            s.line(mid, tip, 10., [28, 117, 103]);
        }
    }
    for j in 0..6 {
        s.circle(x - 4. - j as f32 * 4., y + 18. + j as f32 * 18., 4., GOLD);
    }
}

pub fn landmark(s: &mut Scene, city: City) {
    use City::*;
    match city {
        Wellington => {
            s.line((0., 254.), (398., 114.), 10., INK);
            s.line((0., 262.), (398., 122.), 4., GOLD);
            s.rect(154., 135., 112., 47., RED);
            for j in 0..4 {
                s.rect(162. + 26. * j as f32, 141., 19., 24., IVORY);
            }
            s.rect(146., 128., 128., 8., INK);
            s.line((155., 194.), (261., 157.), 8., CRIMSON);
        }
        Tokyo => {
            for d in [-1., 1.] {
                s.line((248., 85.), (248. + d * 66., 310.), 15., RED);
                for j in 0..5 {
                    let k = j as f32;
                    s.line(
                        (248. + d * k * 10., 100. + k * 40.),
                        (248. - d * (k + 1.) * 11., 140. + k * 40.),
                        6.,
                        IVORY,
                    );
                }
            }
            s.rect(205., 167., 86., 21., CRIMSON);
            s.rect(210., 170., 76., 9., GOLD);
            s.rect(242., 36., 12., 82., IVORY);
            for j in 0..3 {
                s.rect(242., 42. + 22. * j as f32, 12., 11., RED);
            }
            star(s, 248., 31., 7.);
        }
        Manila => {
            palm(s, 126., 181.);
            palm(s, 865., 165.);
            bulbs(s, (113., 122.), (866., 110.), 82., 1.3);
            for (x, y) in [(231., 165.), (371., 193.), (666., 174.), (783., 145.)] {
                s.line((x, y), (x, y + 48.), 3., GOLD);
                for j in 0..5 {
                    let a = std::f32::consts::TAU * (j as f32 / 5. - 0.25);
                    s.line(
                        (x, y + 50.),
                        (x + a.cos() * 32., y + 50. + a.sin() * 32.),
                        12.,
                        GOLD,
                    );
                }
                s.circle(x, y + 50., 12., RED);
                star(s, x, y + 50., 8.);
            }
        }
        Istanbul => {
            for x in [62., 138., 337., 397.] {
                s.rect(x, 128., 14., 183., INK);
                s.rect(x - 4., 157., 22., 8., GOLD);
                peak(s, x + 7., 72., 10., 58., TEAL);
            }
            s.circle(235., 225., 84., [34, 82, 105]);
            s.rect(152., 221., 166., 89., INK);
            s.rect(230., 117., 9., 31., GOLD);
            for i in 0..8 {
                s.rect(160. + i as f32 * 20., 232., 9., 46., GOLD);
            }
        }
        Vienna => {
            tower(s, 232., 165., 64., INK);
            peak(s, 232., 44., 43., 124., [35, 102, 118]);
            star(s, 232., 39., 8.);
            for j in 0..8 {
                s.rect(
                    269. + j as f32 * 11.,
                    197. + (j % 2) as f32 * 8.,
                    11.,
                    95.,
                    if j % 2 == 0 { TEAL } else { GOLD },
                );
            }
        }
        London => {
            tower(s, 239., 138., 70., [70, 46, 67]);
            peak(s, 239., 65., 45., 78., [32, 89, 98]);
            s.circle(239., 178., 29., GOLD);
            s.circle(239., 178., 25., IVORY);
            s.line((239., 178.), (239., 159.), 4., INK);
            s.line((239., 178.), (225., 172.), 4., INK);
            for i in 0..5 {
                tower(s, 64. + i as f32 * 28., 233., 23., INK);
            }
        }
        NewYork => {
            for (w, y) in [(116., 215.), (91., 152.), (65., 115.), (36., 89.)] {
                tower(s, 239., y, w, INK);
            }
            s.rect(235., 35., 8., 56., TEAL);
            star(s, 239., 31., 8.);
            for x in [70., 365., 892.] {
                tower(s, x, 137., 58., [33, 52, 90]);
            }
        }
        Montreal => {
            peak(s, 240., 159., 107., 81., INK);
            s.rect(130., 211., 225., 110., [64, 54, 90]);
            for x in [144., 334.] {
                tower(s, x, 108., 60., INK);
                for d in [-26., 26.] {
                    s.rect(x + d, 80., 6., 32., IVORY);
                }
                s.rect(x - 7., 130., 14., 62., TEAL);
            }
            s.circle(240., 227., 23., TEAL);
            star(s, 240., 227., 16.);
        }
        Vancouver => {
            for (x, y) in [(152., 100.), (311., 76.), (710., 89.)] {
                peak(s, x, y, 137., 214., [54, 68, 109]);
                peak(s, x, y, 34., 53., IVORY);
            }
            for x in [95., 365.] {
                tower(s, x, 123., 18., [37, 140, 127]);
            }
            for i in 0..28 {
                let u = i as f32 / 27.;
                let x = 95. + 270. * u;
                let y = 127. + 379. * u * (1. - u);
                s.line((x, y), (x, 259.), 4., TEAL);
                s.circle(x, y, 3.5, GOLD);
            }
            s.rect(0., 251., 423., 11., [37, 132, 127]);
        }
        Reykjavik => {
            for i in 0..26 {
                let x = 44. + 35. * i as f32;
                let y = 68. + 31. * (x * 0.019).sin();
                s.line((x, y), (x, y + 68.), 20., [78, 192, 170]);
                s.line((x, y), (x, y + 20.), 22., [144, 226, 189]);
            }
            for j in 0..8 {
                for sign in [-1., 1.] {
                    let x = 239. + j as f32 * 13. * sign;
                    let y = 134. + (j * j) as f32 * 2.5;
                    s.rect(x, y, 11., 315. - y, IVORY);
                }
            }
            tower(s, 244., 91., 41., [101, 118, 149]);
            star(s, 244., 74., 9.);
        }
        Honolulu => {
            peak(s, 257., 149., 224., 169., [92, 73, 104]);
            peak(s, 345., 175., 143., 143., [92, 73, 104]);
            palm(s, 118., 151.);
            palm(s, 834., 157.);
            bulbs(s, (120., 168.), (826., 165.), 61., 1.4);
        }
        Nairobi | CapeTown | Rio | BuenosAires => super::southern::skyline(s, city),
        Auckland | Sydney => {}
    }
}
