//! The steady engine, throttle transients and rolling contact share the
//! player's motorbike bus. None of these audio envelopes drive the trip.
use super::{layer, one, BIKE};
use crate::{
    travel::{ramp, CONTACT, LANDING_SECS},
    Page, Run,
};
use hearken::{Audio, Sound};

// Keep throttle and contact cues clear while leaving room for the street band.
const ROAD_LEVEL: f32 = 0.75;

#[derive(Default)]
pub(super) struct Drive {
    engine: Option<Sound>,
    cylinders: Option<Sound>,
    whine: Option<Sound>,
    tyres: Option<Sound>,
    accent: Option<Sound>,
    load: f32,
    since_shift: f64,
}

fn twin(p: &hearken::synth::Params) -> Box<dyn hearken::synth::fundsp::prelude32::AudioUnit> {
    use hearken::synth::fundsp::prelude32::*;
    let rpm = || var(&p.get("rpm")) >> follow(0.10);
    let beat = ((rpm() * 18.) >> sine()) * 0.32 + 0.68;
    let cylinders = ((rpm() * 72.) >> saw()) + ((rpm() * 108.) >> triangle()) * 0.56;
    let rumble = (noise() >> lowpass_hz(310., 0.8)) * 1.6;
    Box::new((((cylinders + rumble) * beat) >> lowpass_hz(510., 0.7)) * 0.094)
}

impl Drive {
    pub fn stop(&mut self, a: &mut Audio, ms: u32) {
        for s in [
            self.engine.take(),
            self.cylinders.take(),
            self.whine.take(),
            self.tyres.take(),
            self.accent.take(),
        ]
        .into_iter()
        .flatten()
        {
            a.stop(s, ms);
        }
    }

    pub fn enter(&mut self, a: &mut Audio, r: &Run, previous: Page) {
        use Page::*;
        self.load = 0.;
        self.since_shift = 10.;
        if let Some(h) = self.accent.take() {
            a.stop(h, 160);
        }
        if !matches!(
            r.page,
            Road | Runway | Lift | Flight | Radio | Reply | Approach | Landing
        ) {
            // Release the throttle on a skip too, without a loud stop sample
            // spilling over the child's first words.
            if previous == Road {
                for id in [self.engine, self.whine, self.tyres].into_iter().flatten() {
                    a.set_pitch_over(id, 0.63, 510);
                }
                if let Some(id) = self.cylinders {
                    a.set_voice_param(id, "rpm", 0.51);
                }
            }
            self.stop(a, if previous == Road { 1250 } else { 295 });
            return;
        }
        if self.cylinders.is_none() {
            let id = a.start_voice(twin, &[("rpm", 0.58)], None, BIKE);
            a.set_volume_over(id, 0., 0);
            self.cylinders = Some(id);
        }
        #[cfg(feature = "recorded-motor")]
        layer(&mut self.engine, a, true, "bike", BIKE, 0.);
        layer(&mut self.whine, a, true, "motor", BIKE, 0.);
        layer(
            &mut self.tyres,
            a,
            matches!(r.page, Road | Lift | Landing),
            "road",
            BIKE,
            0.,
        );
        if r.page == Road && r.elapsed == 0. {
            self.accent = Some(one(a, "crank", BIKE, 0.205 * ROAD_LEVEL, 1.39, 0.));
        }
        self.update(a, r, 0., 1.);
    }

    pub fn shift(&mut self, a: &mut Audio, r: &Run, old: u8) {
        if r.speed == old {
            return;
        }
        let previous = self.load;
        self.load = if r.speed > old { 1. } else { -1. };
        if previous * self.load < 0. {
            if let Some(id) = self.accent.take() {
                a.stop(id, 75);
            }
        }
        // A flurry of button presses steers a single engine instead of
        // layering five attacks. The continuous pitch still follows each tap.
        if self.since_shift >= 0.32 {
            if let Some(id) = self.accent.take() {
                a.stop(id, 100);
            }
            if r.page == Page::Road {
                let (key, gain, pitch) = if self.load > 0. {
                    ("pull", 0.19, 0.95 + r.speed as f32 * 0.08)
                } else {
                    ("coast", 0.163, 1.54 + r.speed as f32 * 0.12)
                };
                #[cfg(not(feature = "recorded-motor"))]
                let key = if key == "pull" { "crank" } else { "air" };
                self.accent = Some(one(a, key, BIKE, gain * ROAD_LEVEL, pitch, 0.));
            }
        }
        self.since_shift = 0.;
    }

    pub fn update(&mut self, a: &mut Audio, r: &Run, dt: f64, space: f32) {
        use Page::*;
        self.since_shift += dt;
        let speed = r.speed as f32 * 0.25;
        let t = r.elapsed;
        let h = r.altitude();
        let release = if self.load < 0. { 1.68 } else { 1.16 };
        let load = self.load * (1. - ramp(self.since_shift, 0.10, release));
        let breathing =
            ((t * 1.63).sin() * 0.017 + (t * 3.41).sin() * 0.007 + (t * 0.54).sin() * 0.024) as f32;
        let (rpm, pulse, road) = match r.page {
            Road => {
                let left = r.duration().unwrap() - t;
                let start = ramp(t, 0.06, 2.45);
                let brake = ramp(left, 0.17, 3.35);
                // Ease off on the approach to the garden before Pip points
                // it out. This follows the road, even with commentary off.
                let approach = 1. - 0.39 * ramp(t / r.duration().unwrap(), 0.598, 0.68);
                let roll = start * brake;
                let power = ramp(t, 0., 0.96) * ramp(left, 0., 0.52);
                let rise = (0.29 + 0.56 * speed + breathing) * roll;
                let torque = load * if load < 0. { 0.158 } else { 0.105 } * brake;
                let rpm = 0.623 + rise + torque + (1. - start) * 0.19 * ramp(t, 0.27, 0.88);
                let street = match r.at {
                    crate::City::Vienna | crate::City::London => 0.72,
                    crate::City::Auckland => 1.,
                    _ => 0.9,
                };
                let body = 0.158 + (0.067 + speed * 0.067) * roll + 0.082 * load;
                (
                    rpm,
                    power * body * street * approach * (0.67 + brake * 0.33),
                    roll,
                )
            }
            Runway => (0.61, 0.098, 0.),
            Lift => {
                let surge = ramp(t, 0., 1.65);
                (
                    0.63 + surge * 0.58 + h * 0.47,
                    (0.105 + surge * 0.16) * (1. - h * 0.85),
                    (1. - ramp(t, 0.95, 1.84)) * surge,
                )
            }
            Flight | Radio | Reply | Approach => {
                let rpm = 0.91 + 0.36 * speed + 0.49 * h + breathing + 0.095 * load;
                (rpm, (0.145 - 0.11 * h).max(0.017), 0.)
            }
            Landing => {
                let roll = 1. - ramp(t, CONTACT, LANDING_SECS);
                (
                    0.59 + 0.52 * roll + 0.48 * h,
                    (0.17 - 0.12 * h) * ramp(LANDING_SECS - t, 0., 0.66),
                    if t < CONTACT { 0. } else { roll },
                )
            }
            _ => return,
        };
        let signal = if r.page == Road {
            space * ROAD_LEVEL
        } else if matches!(r.page, Radio | Reply) {
            0.33
        } else {
            space
        };
        if let Some(id) = self.cylinders {
            a.set_voice_param(id, "rpm", rpm);
            a.set_volume_over(id, (pulse * 2.26 + 0.064 * h) * signal, 80);
        }
        if let Some(id) = self.engine {
            a.set_pitch_over(id, rpm * 1.13, 95);
            a.set_volume_over(id, pulse * signal, 76);
        }
        if let Some(id) = self.whine {
            a.set_pitch_over(id, rpm, 105);
            a.set_volume_over(id, (pulse * 0.095 + h * 0.041) * signal, 90);
        }
        if let Some(id) = self.tyres {
            let rate = 0.48 + road * (0.19 + speed * 0.67);
            let gain = (0.077 + speed * 0.069 - 0.028 * load) * road;
            a.set_pitch_over(id, rate, 70);
            a.set_volume_over(id, gain * signal, 62);
        }
        if let Some(id) = self.accent {
            // Protect nearby horns even if a speed change coincides with one.
            if self.load != 0. {
                a.set_volume_over(
                    id,
                    if self.load > 0. {
                        0.19 * signal
                    } else {
                        0.163 * signal
                    },
                    75,
                );
            }
        }
    }
}
