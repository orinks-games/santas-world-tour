//! Bake fixed Pip cues with the same local engine used at runtime.
//! cargo run --locked --release --example pip_cache -- voices/kokoro-en-q8 pip
#[cfg(feature = "kokoro")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use santas_world_tour::voices::{fixed_lines, ROLES};
    let mut args = std::env::args_os().skip(1);
    let mut model =
        hearken::voice::Kokoro::load(std::path::Path::new(&args.next().expect("Kokoro package")))?;
    let dest = std::path::PathBuf::from(args.next().expect("output folder"));
    std::fs::create_dir_all(&dest)?;
    let lines = fixed_lines();
    let script = dest.join("script.json");
    // Use --changed only with the same pinned voice, engine and speed.
    let previous: Vec<(String, String)> =
        if args.next().is_some_and(|v| v == "--changed") && script.exists() {
            serde_json::from_slice(&std::fs::read(&script)?)?
        } else {
            vec![]
        };
    for entry in &lines {
        let (id, text) = entry;
        if previous.contains(entry) && dest.join(format!("{id}.wav")).is_file() {
            continue;
        }
        println!("{id}");
        let audio = model.synthesize(text, ROLES[0].default_voice, 1.)?;
        std::fs::write(dest.join(format!("{id}.wav")), audio.to_wav())?;
    }
    std::fs::write(script, serde_json::to_string_pretty(&lines)? + "\n")?;
    Ok(())
}

#[cfg(not(feature = "kokoro"))]
fn main() {
    eprintln!("Enable the kokoro feature to generate the fixed dialogue.");
}
