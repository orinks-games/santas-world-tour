//! Colour and silhouette reinforce the written landmark. None is a target.
use super::{star, Scene, CRIMSON, GOLD, INK, IVORY, RED, TEAL};
use crate::{
    travel::{Landmark::*, CONTACT, LANDING_SECS},
    Run,
};

pub fn markings(s: &mut Scene, t: f32, near: f32) {
    // The dashes spread apart on descent and slow after wheel contact.
    let since = (t - CONTACT as f32).max(0.);
    let rollout = LANDING_SECS as f32 - CONTACT as f32;
    let scroll = t.min(CONTACT as f32) + since * (1. - 0.5 * since / rollout);
    for i in 0..7 {
        let u = (i as f32 / 7. + scroll * 0.43).fract();
        let y = 600. - (1. - u * u) * (0.52 + near * 0.48) * 270.;
        let w = (37. + u * u * 124.) * near;
        for side in [-1., 1.] {
            s.rect(
                500. + w * side,
                y,
                (2. + u * 7.) * near,
                (2. + u * 23.) * near,
                GOLD,
            );
        }
    }
}

pub fn landmark(s: &mut Scene, r: &Run, fraction: f32) {
    let Some(mark) = r.landmark() else {
        return;
    };
    let offset = fraction - r.pass_fraction() as f32;
    if !(-0.15..0.26).contains(&offset) {
        return;
    }
    let side = mark.side();
    let x = 500. + side * (259. + offset * 1420.);
    let y = 342. + (offset + 0.15) * 412.;
    match mark {
        Ferry | Jetty | Bosphorus | Flotilla => (), // The existing ferry crosses the quay.
        Airliner => {
            s.line((x - 55., y - 12.), (x + 48., y + 9.), 10., IVORY);
            s.line((x - 3., y), (x + 15., y - 25.), 9., IVORY);
            s.line((x - 3., y), (x - 1., y + 34.), 11., IVORY);
            s.line((x + 35., y + 6.), (x + 43., y - 10.), 8., RED);
            s.circle(x - 51., y - 11., 4., GOLD);
        }
        Tasman | Channel | Inlet | Islands | Reef | Beach => {
            for i in 0..4 {
                s.line(
                    (x + 45., y + 11.),
                    (x + 136., y + 23. - i as f32 * 11.),
                    2.,
                    [175, 209, 215],
                );
            }
            s.line((x - 42., y - 3.), (x + 42., y - 3.), 13., CRIMSON);
            s.rect(x - 19., y - 26., 49., 18., IVORY);
            s.rect(x + 5., y - 39., 10., 14., INK);
            s.circle(x + 10., y - 41., 4., GOLD);
        }
        Cable | Railway | Valley | Peaks | Taxi | Plough => {
            let cable = mark == Cable;
            let cab = matches!(mark, Taxi | Plough);
            let colour = if cab { GOLD } else { RED };
            if cable {
                s.line((x - 134., y - 68.), (x + 151., y - 116.), 3., INK);
                s.line((x, y - 43.), (x, y - 92.), 5., INK);
            } else if !cab {
                s.line((x - 142., y + 6.), (x + 151., y + 6.), 5., INK);
                s.line((x - 142., y + 14.), (x + 151., y + 14.), 3., IVORY);
            }
            s.rect(x - 58., y - 49., 116., 48., colour);
            for j in 0..4 {
                s.rect(
                    x - 51. + 27. * j as f32,
                    y - 42.,
                    21.,
                    23.,
                    if cab { INK } else { IVORY },
                );
            }
            if !cable {
                s.circle(x - 32., y, 10., INK);
                s.circle(x + 32., y, 10., INK);
            }
            if mark == Plough {
                s.line((x + 55., y - 25.), (x + 77., y + 9.), 15., TEAL);
                s.circle(x + 84., y + 5., 10., IVORY);
            }
        }
        Books | Clock => {
            s.line((x, y - 100.), (x, y - 58.), 4., GOLD);
            s.circle(x, y - 37., 24., GOLD);
            s.rect(x - 24., y - 37., 48., 32., GOLD);
            s.rect(x - 33., y - 10., 66., 8., IVORY);
            s.circle(x, y + 4., 6., GOLD);
        }
        Aurora => {
            for i in 0..25 {
                let k = i as f32;
                let h = y - 270. + (k * 0.27).sin() * 32.;
                s.line(
                    (x - 100. + k * 9., h),
                    (x - 75. + k * 9., h - 64.),
                    4.,
                    TEAL,
                );
            }
        }
        Fair | Lanterns | Pass | River | DateLine => {
            for i in -1..=1 {
                let z = x + i as f32 * 49.;
                let h = y + i as f32 * 15.;
                s.circle(z, h, 22., if i == 0 { TEAL } else { CRIMSON });
                star(s, z, h, 12.);
            }
        }
    }
}
