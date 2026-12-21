use super::{one, spot};
use crate::{
    travel::{ramp, Landmark},
    Page, Run,
};
use hearken::{Audio, Bus, Sound};

#[derive(Default)]
pub(super) struct Passing {
    voices: Vec<(Sound, f32, f32)>,
    age: f64,
    side: f32,
}

impl Passing {
    pub fn stop(&mut self, a: &mut Audio) {
        for (id, _, _) in self.voices.drain(..) {
            a.stop(id, 145);
        }
    }

    // Start to make room just before an approaching sound. On a high,
    // fast crossing it may reach the radio stop early. Never delay the call.
    pub fn space(r: &Run) -> f32 {
        if !r.moving() {
            return 1.;
        }
        let seconds = (r.elapsed - r.pass_time()) / r.rate();
        1. - 0.44 * ramp(seconds, -0.78, -0.06) * (1. - ramp(seconds, 1.95, 3.67))
    }

    pub fn update(&mut self, a: &mut Audio, r: &Run, before: f64, dt: f64, centred: bool) {
        let Some(mark) = r.landmark() else {
            return;
        };
        let pass = r.pass_time();
        if before < pass && r.elapsed >= pass {
            self.stop(a);
            self.age = 0.;
            self.side = mark.side();
            use Landmark::*;
            let mut add = |key: &str, gain: f32, pitch: f32| {
                #[cfg(not(feature = "recorded-landmarks"))]
                let key = match key {
                    "peal" => "bell",
                    "jet" => "slipstream",
                    "cicadas" => "snow",
                    _ => key,
                };
                let high = if r.high && r.page == Page::Flight {
                    0.72
                } else {
                    1.
                };
                let level = gain * high;
                let id = one(
                    a,
                    key,
                    Bus::AMBIENCE,
                    level,
                    pitch,
                    if centred { 0. } else { self.side * 0.53 },
                );
                self.voices.push((id, level, pitch));
            };
            match mark {
                Ferry => {
                    add("ferry", 0.264, 1.);
                    add("pier", 0.23, 1.04);
                }
                Cable => {
                    add("rails", 0.228, 0.76);
                    add("bell", 0.29, 1.35);
                }
                Jetty => {
                    add("ferry", 0.211, 1.31);
                    add("wake", 0.25, 1.13);
                }
                Railway => {
                    add("rails", 0.207, 1.62);
                    add("express", 0.093, 1.3);
                }
                Lanterns => add("cicadas", 0.42, 0.88),
                Bosphorus => {
                    add("ferry", 0.209, 0.68);
                    add("wake", 0.184, 0.85);
                }
                Fair => add("carousel", 0.285, 1.),
                Clock => add("bell", 0.46, 0.52),
                Taxi => add("taxi", 0.256, 1.),
                Plough => {
                    add("snow", 0.35, 1.46);
                    add("express", 0.089, 0.9);
                }
                Flotilla => {
                    add("ferry", 0.183, 0.84);
                    add("bell", 0.31, 0.86);
                }
                Books => add("peal", 0.219, 1.05),
                Beach => add("wake", 0.34, 0.93),
                Tasman => {
                    // The upper partial keeps the distant ship audible over
                    // the low strings, including on a small mono speaker.
                    add("ferry", 0.192, 0.76);
                    add("ferry", 0.045, 1.52);
                }
                Valley => add("express", 0.187, 1.2),
                Reef => add("wake", 0.305, 1.16),
                Inlet => {
                    add("pier", 0.31, 1.18);
                    add("ferry", 0.122, 1.24);
                }
                Pass => add("slipstream", 0.243, 0.78),
                River => add("peal", 0.151, 0.78),
                Channel => add("ferry", 0.19, 0.94),
                Airliner => add("jet", 0.187, 0.84),
                Peaks => {
                    add("rails", 0.124, 0.85);
                    add("express", 0.142, 1.);
                }
                Islands => add("wake", 0.285, 0.77),
                Aurora => add("find", 0.219, 1.46),
                DateLine => add("bell", 0.33, 1.),
            }
        } else {
            self.age += dt;
        }
        // The source stays on the announced side, never fully hard-panned.
        // A small Doppler fall and distance envelope also survive a mono mix.
        let near = ramp(self.age, 0., 1.1);
        let behind = ramp(self.age, 1.25, 3.55);
        for &(id, gain, pitch) in &self.voices {
            let pan = if centred {
                0.
            } else {
                self.side * (0.53 + near * 0.28 - behind * 0.45)
            };
            a.set_pan_over(id, pan, 80);
            a.set_pitch_over(id, pitch * (1. - 0.058 * near), 105);
            a.set_volume_over(id, gain * (1. - 0.82 * behind), 80);
        }
    }
}

/// A response on the radio can be heard as well as read. These effects
/// remain optional. The reply and the journal carry all the information.
pub(super) fn answer(a: &mut Audio, r: &Run, centred: bool) -> Option<Sound> {
    use crate::radio::Call::*;
    let last = r.calls.last()?;
    let (key, pitch) = match (last.call, last.second) {
        (Beacon, true) => ("ferry", 0.66),
        (Tracker, true) => ("lesson", 1.),
        (Tracker, false) | (Atlantic, false) => ("bell", 1.),
        (Atlantic, true) => ("carousel", 1.),
        (Garden, _) => ("tunein", 0.88),
        (SouthernGarden, true) => ("chest_open", 0.9),
        (SouthernGarden, false) => ("bell", 0.86),
        (Aurora, _) => ("chime", 1.24),
        (Whales, second) => ("song", if second { 1.14 } else { 0.91 }),
        _ => return None,
    };
    Some(spot(
        a,
        key,
        if centred { 0. } else { -0.73 },
        1.2,
        0.117,
        pitch,
    ))
}
