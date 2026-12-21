//! Maintain the game-side gettext template with Hearken's own extractor.
use hearken::screens::help::sections;
use hearken_l10n_tools::{check, extract, Entry, Project};
fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut entries = Vec::new();
    for section in sections(santas_world_tour::HELP) {
        for text in [section.title, section.body] {
            let mut entry = Entry::new(&text);
            entry.refs.push("help.md".into());
            entries.push(entry);
        }
    }
    // The heuristic Rust scanner skips accented place names, very short
    // prompts, and patterns containing only placeholders. These still
    // need independent translations and placeholder checks.
    for (source, texts) in [
        (
            "src/story.rs",
            &[
                "{city}. {goal}.",
                "{clue} {question}",
                "{enter} continues.",
                "{fly} lands.",
                "{speaker}.",
            ][..],
        ),
        (
            "src/journal.rs",
            &[
                "{city}. {letter}",
                "{city}. {text}",
                "{name}. {text}",
                "{name}. {who}. {reply}",
            ],
        ),
        ("src/workshop/mod.rs", &["{text}.", "{city}. {title}.", "{v} turns this card.", "{sound}. {story}"]),
        ("src/story.rs", &["{goal}. {name}."]),
        ("src/desk/copy.rs", &["Grandma", "Pip", "{speaker}. {words}"]),
        ("src/desk/lines.rs", &["Channel 3000. 87.7 FM.", "Next question."]),
        ("src/home.rs", &["{sound}. {title}.", "{who}. {name}."]),
        ("src/crossing/echoes.rs", &["{payoff} {song}."]),
        ("src/journal.rs", &["{site}. {sound}. {story}"]),
        ("src/delivery.rs", &["{clue} {question}", "{name}, {state}"]),
        ("src/voices.rs", &["Sól"]),
        ("src/adventure/desk.rs", &["{enter} resumes.", "{enter} starts."]),
        ("src/adventure/screen.rs", &["{city}. {title}. {place}.", "{place}.", "{part}, {setting}."]),
        ("src/story.rs", &["{site}, {region}"]),
        ("src/audio.rs", &[
            "Direction cues, stereo",
            "Direction cues, centred",
            "Centre passing sounds, runners and delivery effects for one ear. Status gives the direction in words.",
        ]),
    ] {
        for text in texts {
            let mut entry = Entry::new(text);
            entry.refs.push(source.into());
            entries.push(entry);
        }
    }
    for city in santas_world_tour::geography::WEATHER_CITIES {
        let story = city.again();
        for text in [
            city.name(),
            city.country(),
            story.letter,
            story.road,
            story.title,
            story.pip,
        ] {
            entries.push(Entry::new(text));
        }
    }
    use santas_world_tour::crossing::{Activity, Site::*, Tone::*};
    for site in [Lagoon, Theatre, Windows, Station, Studio, Polar] {
        for text in [site.name(), site.invitation(), Activity::new(site).title()] {
            entries.push(Entry::new(text));
        }
    }
    for tone in [
        Knock, Whistle, Horse, Bird, Hearth, Harbour, Fiddle, Rails, Bell, Water, MessBell, Parka,
    ] {
        entries.push(Entry::new(tone.name()));
    }
    entries.extend(
        santas_world_tour::voices::script()
            .into_iter()
            .map(|part| Entry::new(part.text)),
    );
    let mut stems = Vec::new();
    for take in santas_world_tour::desk::takes() {
        if take.name != "ID" {
            entries.push(Entry::new(take.words));
        }
        stems.push(take.name.into());
    }
    for (id, text) in santas_world_tour::voices::fixed_lines() {
        stems.push(id);
        entries.push(Entry::new(&text));
    }
    let project = Project {
        lang_dir: root.join("lang"),
        root,
        template_name: "santas-world-tour.pot".into(),
        header: Project::header_for(
            "santas-world-tour",
            "https://github.com/orinks-games/santas-world-tour/issues",
        ),
        entries,
        // Internal field names, phase IDs and file stems are never spoken.
        exclude: "parked welcome pack radio reply bike road letter gift place reunion route delivery thanks home runway lift flight approach landing postcard ending clue question next progress name state count tours endings finds city text cities km who section page pages left right down up speaker route-weather controls goal visit degrees distance words sky time day rise weather enter fly key speed from to item index total performances pip source temp wind encounter souvenir read arrival light site sites invitation difference effect song payoff story sound sounds notes title picture items signal ship answer shapes floor adventure receipt part setting news region place cargo first second journal totals press private brake off gate choir theme parcel-desk"
            .split_whitespace().map(String::from).chain(stems).collect(),
        sources: vec!["src".into()],
        skip_paths: vec!["src/art/".into(), "src/audio.rs".into(), "src/audio/".into()],
        ..Project::default()
    };
    let verify = std::env::args().any(|arg| arg == "--check");
    let mut bad = false;
    for (path, text) in extract::stale(&project).expect("extract messages") {
        // Don't create a dozen empty language files. Translators can start
        // from the POT and the engine will then maintain each actual PO.
        if !path.exists() && path.extension().is_some_and(|e| e == "po") {
            continue;
        }
        if verify {
            eprintln!("Stale translation file {}", path.display());
            bad = true;
        } else {
            std::fs::create_dir_all(&project.lang_dir).unwrap();
            std::fs::write(path, text).expect("update catalog");
        }
    }
    for path in std::fs::read_dir(&project.lang_dir)
        .unwrap()
        .flatten()
        .map(|x| x.path())
    {
        if path.extension().is_some_and(|e| e == "po") {
            let code = path.file_stem().unwrap().to_str().unwrap();
            let (problems, _, _) =
                check::check_file(&project, code, &path).expect("check translation");
            for issue in problems {
                eprintln!("{issue}");
                bad = true;
            }
        }
    }
    println!(
        "{} translatable entries",
        extract::template(&project).unwrap().len()
    );
    std::process::exit(i32::from(bad));
}
