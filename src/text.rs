//! Hearken normally translates a finished sentence. A line such as
//! "{city}. {goal}." has no fixed English words to match, and its parameters
//! may themselves be translated. Resolve only these named patterns up front
//! from the same PO files. Hearken still supplies the parser and language.
use crate::{Ctx, Ride};
use hearken::{l10n, language::lang_folders, Game};
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub struct Formats {
    language: String,
    patterns: HashMap<String, String>,
}

fn fields(text: &str) -> Option<BTreeSet<&str>> {
    let mut names = BTreeSet::new();
    for segment in text.split('{').skip(1) {
        let (key, _) = segment.split_once('}')?;
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        names.insert(key);
    }
    Some(names)
}

pub fn refresh(ctx: &mut Ctx<Ride>) {
    let code = ctx.translator.language();
    let formats = &mut ctx.game.formats;
    if formats.language == code {
        return;
    }
    formats.language = code.to_owned();
    formats.patterns.clear();
    if ctx.translator.is_english() {
        return;
    }
    let folders = lang_folders(&ctx.paths.data_dir);
    let Some(raw) = l10n::catalog_text(&folders, code, Ride::translation_catalogs()) else {
        return;
    };
    let Ok(entries) = l10n::po::parse(&raw) else {
        return;
    };
    for entry in entries {
        if entry.msgid.contains('{')
            && entry.msgctxt.is_none()
            && !entry.is_fuzzy()
            && fields(&entry.msgid).is_some_and(|keys| Some(keys) == fields(&entry.msgstr))
        {
            formats.patterns.insert(entry.msgid, entry.msgstr);
        }
    }
}

pub fn line(ctx: &Ctx<Ride>, template: &str, values: &[(&str, String)]) -> String {
    if !template.contains('{') {
        return ctx.tr(template);
    }
    let pattern = ctx
        .game
        .formats
        .patterns
        .get(template)
        .map_or(template, String::as_str);
    let mut out = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some((before, tail)) = rest.split_once('{') {
        let Some((field, after)) = tail.split_once('}') else {
            break;
        };
        out.push_str(before);
        if let Some((_, value)) = values.iter().find(|(k, _)| *k == field) {
            out.push_str(value);
        } else {
            debug_assert!(false, "missing parameter {field} in {template}");
        }
        rest = after;
    }
    out.push_str(rest);
    out
}
