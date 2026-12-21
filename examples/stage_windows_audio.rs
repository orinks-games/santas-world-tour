//! Stage Windows editions using the pinned Hearken sound pack.
//! The shared audio key only reaches the child Cargo builds.
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io, path::Path, process::Command};

const OPEN: &[&str] = &[
    "coastline.ogg",
    "jet.ogg",
    "pier.ogg",
    "surf.ogg",
    "wake.ogg",
    "wash.ogg",
];
const STATION: &str = "station/holiday_day_ident_breakfast_bells.wav";
const STATION_HASH: &str = "9d83908aa1711ffb35390211e9357d599cd173b51c9640a4d7e2235c55b2800e";

fn main() -> Result<(), Box<dyn Error>> {
    if !cfg!(all(windows, target_arch = "x86_64")) {
        return Err("Run the audio stage on Windows x64".into());
    }
    let mut args = env::args_os().skip(1);
    let stage = args.next().ok_or("provide a new staging directory")?;
    let cast = args
        .next()
        .ok_or("provide the verified performances folder")?;
    let station = args
        .next()
        .ok_or("provide the owner's station master file")?;
    let editions: &[(&str, &str)] =
        match args.next().as_deref() {
            None => &[
                ("seasonal", "packed-audio,seasonal-only"),
                ("private-live", "packed-audio"),
            ],
            Some(flag) if flag == "--noncommercial" => &[("noncommercial", "packed-audio")],
            _ => return Err(
                "expected stage, performances and station master paths, optionally --noncommercial"
                    .into(),
            ),
        };
    if args.next().is_some() {
        return Err("unexpected arguments after --noncommercial".into());
    }
    let stage = Path::new(&stage);
    let cast = Path::new(&cast);
    let station = fs::read(station)?;
    let station_hash = format!("{:x}", Sha256::digest(&station));
    if station.len() != 1_554_684 || station_hash != STATION_HASH {
        return Err("station master differs from the approved WAV".into());
    }
    fs::create_dir(stage)?;
    let input = stage.join("to-pack");
    let open = stage.join("open-audio");
    fs::create_dir(&input)?;
    fs::create_dir(&open)?;

    // Include only the reviewed sources tracked by the game. Keep the
    // attribution-licensed field layers readable without the game or pack.
    let tracked = Command::new("git")
        .args(["ls-files", "-z", "--", "sounds"])
        .output()?;
    if !tracked.status.success() {
        return Err("Could not enumerate the tracked sounds".into());
    }
    let tracked = std::str::from_utf8(&tracked.stdout)?;
    let mut packed = Vec::new();
    for source in tracked.split_terminator('\0').map(Path::new) {
        if source.extension().is_none_or(|ext| ext != "ogg") {
            continue;
        }
        let name = source
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("invalid audio name")?;
        if OPEN.contains(&name) {
            fs::copy(source, open.join(name))?;
        } else {
            fs::copy(source, input.join(name))?;
            packed.push(name.to_owned());
        }
    }
    if packed.is_empty() || fs::read_dir(&open)?.count() != OPEN.len() {
        return Err("The reviewed field recordings are incomplete".into());
    }

    fs::create_dir(input.join("performances"))?;
    fs::create_dir(input.join("station"))?;
    for part in santas_world_tour::voices::script() {
        let path = cast.join(&part.file);
        let required = part.file.starts_with("santa-")
            || part.file.starts_with("grandma-")
            || part.file.starts_with("radio-southerngarden")
            || ["letter-auckland.wav", "radio-garden.wav"].contains(&part.file.as_str());
        if !required && !path.is_file() {
            continue;
        }
        let wave = fs::read(&path)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", part.file)))?;
        if !part.accepts(&wave) {
            return Err(format!("Invalid performance: {}", part.file).into());
        }
        let relative = format!("performances/{}", part.file);
        fs::write(input.join(&relative), wave)?;
        packed.push(relative);
    }
    fs::create_dir(input.join("performances/story"))?;
    let mut pickup_checksums: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("story-pickup-checksums.json"))?;
    for name in santas_world_tour::voices::story_files() {
        let file = format!("story/{name}.wav");
        let wave = fs::read(cast.join(&file))?;
        if !santas_world_tour::voices::valid_story_wave(&wave) {
            return Err(format!("Invalid story performance: {file}").into());
        }
        if let Some(expected) = pickup_checksums.remove(name) {
            let actual = format!("{:x}", Sha256::digest(&wave));
            if actual != expected {
                return Err(
                    format!("Story pickup does not match the approved master: {file}").into(),
                );
            }
        }
        let relative = format!("performances/{file}");
        fs::write(input.join(&relative), wave)?;
        packed.push(relative);
    }
    if !pickup_checksums.is_empty() {
        return Err("Approved story pickup is absent from the catalogue".into());
    }
    fs::write(input.join(STATION), station)?;
    packed.push(STATION.into());

    let key = hearken_pack::new_key()?;
    let pack_path = stage.join(hearken_pack::FILE_NAME);
    hearken_pack::write(&input, &pack_path, &key)?;
    let mut check = hearken_pack::Pack::open(&pack_path, &key)?;
    if check.len() != packed.len() {
        return Err("Packed inventory differs from the source inventory".into());
    }
    for source in &packed {
        let (name, _) = source.rsplit_once('.').ok_or("missing audio extension")?;
        if check.read(name)? != Some(fs::read(input.join(source))?) {
            return Err(format!("Packed audio differs for {name}").into());
        }
        fs::remove_file(input.join(source))?;
    }
    fs::remove_dir(input.join("performances/story"))?;
    fs::remove_dir(input.join("performances"))?;
    fs::remove_dir(input.join("station"))?;
    fs::remove_dir(&input)?;
    drop(check);
    let pack_hash = format!("{:x}", Sha256::digest(fs::read(&pack_path)?));
    for &(edition, features) in editions {
        let folder = stage.join(edition);
        fs::create_dir(&folder)?;
        build(&folder, features, &key)?;
        fs::write(folder.join("AUDIO-STAGE.txt"), format!(
            "Edition: {edition}\nPacked clips: {}\nOpen field recordings: {}\nPack SHA256: {pack_hash}\nStation SHA256: {station_hash}\n",
            packed.len(), OPEN.len(),
        ))?;
    }
    println!(
        "Verified {} packed clips and {} open field recordings.",
        packed.len(),
        OPEN.len()
    );
    Ok(())
}

fn build(folder: &Path, features: &str, key: &[u8; 32]) -> io::Result<()> {
    let target = env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into());
    let status = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args([
            "build",
            "--locked",
            "--offline",
            "--release",
            "--bin",
            "santas-world-tour",
            "--features",
            features,
        ])
        .env("HEARKEN_PACK_KEY", hearken_pack::key_hex(key))
        .env_remove("HEARKEN_SEAL_KEY")
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Windows player build failed"));
    }
    let bin = Path::new(&target).join("release");
    fs::copy(
        bin.join("santas-world-tour.exe"),
        folder.join("santas-world-tour.exe"),
    )?;
    for name in ["SDL2.dll", "prism.dll"] {
        if bin.join(name).is_file() {
            fs::copy(bin.join(name), folder.join(name))?;
        }
    }
    Ok(())
}
