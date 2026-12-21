//! Render the offline Pip takes. Master them with tools/master_desk.py.
#[cfg(feature = "kokoro")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, fs, path::PathBuf};
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let package = args.next().expect("kokoro-en-q8 folder");
    let folder = args.next().expect("raw WAV output folder");
    fs::create_dir_all(&folder)?;
    let mut engine = hearken::voice::Kokoro::load(&package)?;
    let takes = santas_world_tour::desk::takes();
    for take in takes.iter().filter(|take| take.voice == "bm_fable") {
        let audio = engine.synthesize(take.words, take.voice, take.rate)?;
        fs::write(folder.join(format!("{}.wav", take.name)), audio.to_wav())?;
    }
    fs::write(
        folder.join("script.json"),
        serde_json::to_string_pretty(&takes)? + "\n",
    )?;
    Ok(())
}

#[cfg(not(feature = "kokoro"))]
fn main() {
    eprintln!("Enable kokoro to render the cast.");
}
