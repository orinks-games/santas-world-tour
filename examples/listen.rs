//! Render the real game mix with Kira's device-free backend. The platform
//! screen reader has its own output, so it is not in this file.
mod support;
use santas_world_tour::{Ride, Title, World};
use hearken::{Audio, Ctx, Game, Headless, KiraBackend, State};
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufWriter, Seek, SeekFrom, Write},
};

const RATE: u32 = 44_100;
struct Start;
impl State<Ride> for Start {
    fn name(&self) -> &'static str {
        "christmas_ride_monitor"
    }
    fn help(&self, _: &Ctx<Ride>) -> String {
        String::new()
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        let backend = KiraBackend::offline(RATE).expect("offline backend");
        ctx.install_audio(Audio::new(
            Box::new(backend),
            Ride::builtin_clips().unwrap(),
        ));
        ctx.reset_to(Title::default());
    }
}
fn header(out: &mut impl Write, frames: u32) -> io::Result<()> {
    out.write_all(b"RIFF")?;
    out.write_all(&(frames * 4 + 36).to_le_bytes())?;
    out.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 4).to_le_bytes())?;
    out.write_all(b"\x04\0\x10\0data")?;
    out.write_all(&(frames * 4).to_le_bytes())
}
fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("output WAV file");
    let mut out = BufWriter::new(File::create(path)?);
    let mut h = Headless::new(World::for_player(), Start);
    h.frame(0.);
    header(&mut out, 0)?;
    // Kira mixes whole buffers. Carry the few frames past a command
    // boundary forward, including across a preroll, or the audio clock
    // drifts ahead and the WAV header crops the end of longer takes.
    let mut buffered = VecDeque::new();
    let mut frames = 0;
    let mut realtime = false;
    let mut record = true;
    let mut clipped = 0;
    for arg in args {
        if let Some(phase) = arg.strip_prefix('=') {
            assert_eq!(h.phase(), Some(phase), "unexpected scene at frame {frames}");
            continue;
        }
        if arg == "--preroll" || arg == "--record" {
            record = arg == "--record";
            continue;
        }
        if arg == "--centred" {
            h.app.ctx.settings.game.centred_cues = true;
            continue;
        }
        if arg == "--realtime" {
            realtime = true;
            continue;
        }
        let finish_voice = arg == "--finish-voice";
        if finish_voice || arg.starts_with('+') {
            let t = if finish_voice {
                45.
            } else {
                arg[1..].parse::<f64>().expect("seconds")
            };
            assert!((0.0..=600.).contains(&t));
            let mut left = (t * f64::from(RATE)).round() as usize;
            while left > 0 && (!finish_voice || h.app.ctx.commentary_speaking()) {
                let began = std::time::Instant::now();
                let n = left.min(7 * 128);
                let dt = n as f64 / f64::from(RATE);
                h.frame(dt);
                if buffered.len() < n {
                    let need = n - buffered.len();
                    buffered.extend(h.app.ctx.audio.render(need).expect("offline"));
                }
                for frame in buffered.drain(..n) {
                    for channel in frame {
                        assert!(channel.is_finite());
                        if record {
                            if channel.abs() > 1. {
                                clipped += 1;
                            }
                            out.write_all(
                                &((channel.clamp(-1., 1.) * 32767.) as i16).to_le_bytes(),
                            )?;
                        }
                    }
                }
                if realtime || finish_voice {
                    std::thread::sleep(
                        std::time::Duration::from_secs_f64(dt).saturating_sub(began.elapsed()),
                    );
                }
                left -= n;
                if record {
                    frames += n as u32;
                }
            }
            if finish_voice {
                assert!(
                    !h.app.ctx.commentary_speaking(),
                    "performance still active after 45 seconds"
                );
            }
        } else {
            support::press(&mut h, &arg);
        }
    }
    // A long script with no mixture frames between inputs can exhaust
    // the renderer. A fallback beep is never a valid example of a game cue.
    // Menu effects deliberately use Hearken's stock UI sounds.
    let missing: Vec<_> = h
        .app
        .ctx
        .audio
        .missing_clips()
        .into_iter()
        .filter(|key| !key.starts_with("ui/"))
        .collect();
    assert!(
        missing.is_empty(),
        "Unavailable game clips {missing:?}. Allow time between inputs."
    );
    assert_eq!(out.stream_position()?, 44 + u64::from(frames) * 4);
    out.seek(SeekFrom::Start(0))?;
    header(&mut out, frames)?;
    out.flush()?;
    eprintln!("{frames} frames, {clipped} samples outside full scale");
    for line in &h.app.ctx.transcript {
        println!("{line}");
    }
    Ok(())
}
