//! Audition the same line in each British male Kokoro voice. Local files only.
#[cfg(feature = "kokoro")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args_os().collect::<Vec<_>>();
    let package = std::path::Path::new(args.get(1).expect("path to kokoro-en-q8"));
    let dest = std::path::Path::new(args.get(2).expect("output directory"));
    std::fs::create_dir_all(dest)?;
    let mut model = hearken::voice::Kokoro::load(package)?;
    for name in ["bm_daniel", "bm_fable", "bm_george", "bm_lewis"] {
        let clip=model.synthesize("Happy Christmas, Santa. Pip here. The runners fold out for flight. I checked that bit twice.",name,1.)?;
        std::fs::write(dest.join(format!("{name}.wav")), clip.to_wav())?;
    }
    Ok(())
}
#[cfg(not(feature = "kokoro"))]
fn main() {
    eprintln!("Use --features kokoro and supply a package directory and an output directory.");
}
