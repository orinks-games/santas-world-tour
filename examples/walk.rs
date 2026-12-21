//! Pass keys, seconds (e.g. +5.5), --contrast, --still, --text=100..200
//! and optional BMP filenames in order. Only the temporary player is affected.
use santas_world_tour::{Ride, Title, World};
mod support;
use hearken::Headless;
use std::{fs::OpenOptions, io::Write};

fn main() {
    let mut h = Headless::<Ride>::new(World::default(), Title::default());
    let mut size = (1280, 720);
    for arg in std::env::args().skip(1) {
        if let Some(expected) = arg.strip_prefix('=') {
            assert_eq!(h.phase(), Some(expected), "unexpected scene");
            continue;
        }
        if arg == "--contrast" {
            h.app.ctx.settings.display.high_contrast = true;
        } else if arg == "--still" {
            h.app.ctx.settings.display.reduced_motion = true;
        } else if let Some(scale) = arg.strip_prefix("--text=") {
            h.app.ctx.settings.display.text_percent = scale.parse().expect("text percentage");
        } else if let Some(path) = arg.strip_prefix("--checkpoint=") {
            let data = h.app.ctx.vault.read("ride.json").trusted().expect("no saved trip");
            OpenOptions::new().write(true).create_new(true).open(path)
                .expect("new fixture filename").write_all(&data).expect("write fixture");
        } else if arg.ends_with(".bmp") {
            hearken::visuals::save_bmp(&h.app.visual_scene(), size, arg.as_ref())
                .expect("save frame");
        } else if let Some(t) = arg.strip_prefix('+') {
            let mut secs = t.parse::<f64>().expect("seconds");
            assert!((0.0..=3600.).contains(&secs));
            while secs > 0. {
                let dt = secs.min(0.05);
                h.frame(dt);
                secs -= dt;
            }
        } else if let Some((w, h)) = arg.split_once('x') {
            size = (w.parse().unwrap(), h.parse().unwrap());
        } else {
            support::press(&mut h, &arg);
        }
        println!("{} [{}]", h.app.top_name(), h.phase().unwrap_or("menu"));
        for sentence in h.spoken() {
            println!("  {sentence}");
        }
        h.clear();
    }
}
