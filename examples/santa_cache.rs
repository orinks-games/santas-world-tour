//! Assemble known scenes from approved cast takes, Mora and local Kokoro.
#[cfg(feature = "kokoro")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    cast::run()
}

#[cfg(feature = "kokoro")]
mod cast {
    use santas_world_tour::voices::{script, Part};
    use serde::Serialize;
    use std::{env, error::Error, fs, path::PathBuf};

    const MARKERS: &[(&str, &str)] = &[
        ("Santa.", "Santa"),
        ("Pip.", "Pip"),
        ("Grandma, on the radio.", "Grandma"),
        ("Grandma.", "Grandma"),
        ("Maia.", "Maia"),
        ("Deniz.", "Deniz"),
    ];

    #[derive(Debug, Serialize)]
    struct Turn<'a> {
        speaker: &'a str,
        text: &'a str,
        take: Option<String>,
    }

    fn takes_for(file: &str, speaker: &str, index: usize) -> Option<String> {
        let name = match (speaker, file) {
            ("Santa", "santa-honolulu-porch.wav") if index == 0 => "santa-porch-opening",
            ("Santa", "santa-honolulu-porch.wav") => "santa-porch-reply",
            ("Santa", "santa-honolulu-promise.wav") => "santa-promise",
            ("Santa", _) => file.strip_suffix(".wav")?,
            ("Maia", "santa-honolulu-promise.wav") => "maia-promise",
            ("Maia", _) => return Some(format!("maia-{}", file.strip_suffix(".wav")?)),
            ("Deniz", "santa-istanbul-try.wav") => "deniz-istanbul-try",
            ("Grandma", "santa-manila-invitation.wav") => "MANILA_GRANDMA",
            ("Grandma", "santa-vienna-invitation.wav") => "VIENNA_GRANDMA",
            ("Narrator", _) => {
                return Some(format!(
                    "narrator-{}-{}",
                    file.strip_suffix(".wav")?,
                    index + 1
                ));
            }
            _ => return None,
        };
        Some(name.to_owned())
    }

    fn turns(part: &Part) -> Vec<Turn<'static>> {
        let (mut speaker, mut text) = (part.speaker, part.text);
        if let "Maia, back garden" = speaker {
            speaker = "Maia";
        }
        if speaker == "Santa's party" {
            speaker = "Narrator";
        }
        let mut turns = Vec::new();
        loop {
            let change = if part.speaker == "Santa's party" {
                MARKERS
                    .iter()
                    .filter_map(|(marker, next)| {
                        text.match_indices(marker)
                            .find(|(position, _)| {
                                *position == 0
                                    || text[..*position].ends_with(". ")
                                    || text[..*position].ends_with("? ")
                                    || text[..*position].ends_with("! ")
                            })
                            .map(|(position, _)| (position, *marker, *next))
                    })
                    .min_by_key(|(position, _, _)| *position)
            } else {
                None
            };
            let words = change
                .map_or(text, |(position, _, _)| &text[..position])
                .trim();
            if !words.is_empty() {
                turns.push(Turn {
                    speaker,
                    text: words,
                    take: takes_for(&part.file, speaker, turns.len()),
                });
            }
            let Some((position, marker, next)) = change else {
                break;
            };
            speaker = next;
            text = text[position + marker.len()..].trim_start();
        }
        turns
    }

    fn cast_parts() -> impl Iterator<Item = Part> {
        script().into_iter().filter(|part| {
            (part.file.starts_with("santa-") && part.file != "santa-desk-square.wav")
                || part.file.starts_with("radio-southerngarden")
                || ["radio-garden.wav", "letter-auckland.wav"].contains(&part.file.as_str())
        })
    }

    pub fn run() -> Result<(), Box<dyn Error>> {
        let mut args = env::args_os().skip(1).map(PathBuf::from);
        let model = args
            .next()
            .ok_or("provide the Kokoro model path or --script")?;
        if model.as_os_str() == "--script" {
            let script = cast_parts()
                .map(|part| (part.file.clone(), turns(&part)))
                .collect::<std::collections::BTreeMap<_, _>>();
            serde_json::to_writer_pretty(std::io::stdout().lock(), &script)?;
            return Ok(());
        }
        let output = args.next().ok_or("provide the scene output directory")?;
        let cast = args
            .next()
            .ok_or("provide the approved individual cast WAV directory")?;
        let mora = args
            .next()
            .ok_or("provide the mastered Mora cameo directory")?;
        let rest: Vec<_> = args.collect();
        let worldwide = rest.iter().any(|arg| arg.as_os_str() == "--worldwide");
        let only = rest.iter().find(|arg| arg.as_os_str() != "--worldwide");
        fs::create_dir_all(&output)?;
        let mut engine = hearken::voice::Kokoro::load(&model)?;
        for part in cast_parts() {
            if only
                .as_ref()
                .is_some_and(|name| !part.file.starts_with(name.to_string_lossy().as_ref()))
            {
                continue;
            }
            let turns = turns(&part);
            let mut wave = Vec::new();
            for (index, turn) in turns.iter().enumerate() {
                let take = match (turn.speaker, turn.take.as_deref()) {
                    ("Grandma", Some(take)) => fs::read(mora.join(format!("{take}.wav")))?,
                    ("Santa" | "Maia" | "Deniz", Some(take)) => {
                        fs::read(cast.join(format!("{take}.wav")))?
                    }
                    ("Narrator", Some(take)) if worldwide => {
                        fs::read(cast.join(format!("{take}.wav")))?
                    }
                    ("Grandma" | "Santa" | "Maia" | "Deniz", None) => {
                        return Err("missing cast mapping".into())
                    }
                    ("Pip", _) => engine.synthesize(turn.text, "bm_fable", 1.0)?.to_wav(),
                    _ => engine.synthesize(turn.text, "af_sarah", 1.0)?.to_wav(),
                };
                if !part.accepts(&take) || take[24..28] != 24_000u32.to_le_bytes() {
                    return Err(format!(
                        "{} turn {} must be canonical 24 kHz mono PCM",
                        part.file,
                        index + 1
                    )
                    .into());
                }
                if index == 0 {
                    wave.extend_from_slice(&take);
                } else {
                    let gap = if part.file.ends_with("-porch.wav") {
                        31_200
                    } else {
                        11_040
                    };
                    wave.resize(wave.len() + gap, 0);
                    wave.extend_from_slice(&take[44..]);
                }
            }
            let length = u32::try_from(wave.len().checked_sub(44).ok_or("empty performance")?)?;
            wave[4..8].copy_from_slice(&(length + 36).to_le_bytes());
            wave[40..44].copy_from_slice(&length.to_le_bytes());
            if !part.accepts(&wave) {
                return Err(format!("{} is too long for playback", part.file).into());
            }
            fs::write(output.join(part.file), wave)?;
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_cast_turn_has_a_unique_take_and_labels_remain_unspoken() {
            let all: Vec<_> = cast_parts().flat_map(|part| turns(&part)).collect();
            for (role, expected) in [("Santa", 11), ("Maia", 4), ("Grandma", 2)] {
                let matches: Vec<_> = all.iter().filter(|turn| turn.speaker == role).collect();
                assert_eq!(matches.len(), expected, "{role}: {matches:?}");
                let names: std::collections::BTreeSet<_> = matches
                    .iter()
                    .map(|turn| turn.take.as_ref().expect(role))
                    .collect();
                assert_eq!(names.len(), expected);
            }
            let deniz: Vec<_> = all.iter().filter(|turn| turn.speaker == "Deniz").collect();
            assert_eq!(deniz.len(), 1);
            assert_eq!(deniz[0].text, "Very thorough of you.");
            assert_eq!(deniz[0].take.as_deref(), Some("deniz-istanbul-try"));
            assert!(all
                .iter()
                .any(|turn| turn.speaker == "Santa"
                    && turn.text == "All right, Deniz. Best of eleven."));
            assert!(all
                .iter()
                .any(|turn| turn.speaker == "Pip" && turn.text == "When did she stop?"));
            let porch = cast_parts()
                .find(|part| part.file == "santa-honolulu-porch.wav")
                .unwrap();
            let porch = turns(&porch);
            assert_eq!(porch[0].take.as_deref(), Some("santa-porch-opening"));
            assert!(porch[0].text.starts_with("My ex-wife"));
            assert_eq!(porch[2].take.as_deref(), Some("santa-porch-reply"));
            assert!(porch[2].text.starts_with("About three years"));
        }
    }
}

#[cfg(not(feature = "kokoro"))]
fn main() {
    eprintln!("Enable kokoro to render the voices.");
}
