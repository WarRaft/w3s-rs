//! The text form of a sound file, for people to read and edit: BNI (INI
//! as the game reads it, `bni-rs`), a `[w3s]` section first, then each
//! sound as a section named after its variable, in file order.
//!
//! ```ini
//! [w3s]
//! version=1
//!
//! [gg_snd_AltarOfKingsWhat1]
//! file="Buildings\Human\AltarOfKings\AltarOfKingsWhat1.wav"
//! eax="DefaultEAXON"
//! flags=0x00000006
//! fade_in=10
//! fade_out=10
//! volume=default
//! pitch=default
//! ...
//! ```
//!
//! `default` is World Editor's "use default" ([`DEFAULT_INT`],
//! [`DEFAULT_REAL`]): the game's own value applies. The names of the EAX
//! setting (the game's files), the channel ([`CHANNELS`](crate::CHANNELS))
//! and the flags ([`FLAGS`](crate::FLAGS)) are the editor's to show. Strings are quoted ([`bni_rs::string`]); numbers are
//! written as the shortest decimal that reads back as the same `f32` (a
//! NaN as `0x` and its bits), so the text gives back the exact bytes. A
//! field left out takes [`Sound::new`]'s value.

use bni_rs::Document;
use bni_rs::ast::{Field, Item};
use bni_rs::string::{quote, unquote};
use parser_rs::{ParseError, Span};

use crate::{DEFAULT_INT, DEFAULT_REAL, NUMBERS, Reforged, Sound, Sounds, VERSIONS, Value};

/// The first section's name.
pub const HEADER: &str = "w3s";

/// The fields before the numbers ([`Sound::numbers`]), in the order the
/// text writes them.
pub const HEAD_FIELDS: [&str; 3] = ["file", "eax", "flags"];

/// The keys of a sound's [`Reforged`] fields (versions 2 and 3), in the
/// text's order; `unknown_12` version 3's alone.
pub const REFORGED_FIELDS: [&str; 13] = ["name_2", "label", "file_2", "unknown_3", "unknown_4", "unknown_5", "unknown_6", "unknown_7", "unknown_8", "unknown_9", "unknown_10", "unknown_11", "unknown_12"];

/// [`Reforged`]'s strings and integers by their keys.
fn reforged_text(r: &Reforged, version: u32) -> Vec<(&'static str, String)> {
    let mut out = vec![
        ("name_2", quote(&r.name_2)),
        ("label", quote(&r.label)),
        ("file_2", quote(&r.file_2)),
        ("unknown_3", value_text(Value::Int(r.unknown_3))),
        ("unknown_4", quote(&r.unknown_4)),
        ("unknown_5", value_text(Value::Int(r.unknown_5))),
        ("unknown_6", quote(&r.unknown_6)),
        ("unknown_7", value_text(Value::Int(r.unknown_7))),
        ("unknown_8", quote(&r.unknown_8)),
        ("unknown_9", quote(&r.unknown_9)),
        ("unknown_10", quote(&r.unknown_10)),
        ("unknown_11", quote(&r.unknown_11)),
    ];
    if version >= 3 {
        out.push(("unknown_12", value_text(Value::Int(r.unknown_12))));
    }
    out
}

/// Every key a sound's section may have, in the text's order (version 1's;
/// 2 and 3 add [`REFORGED_FIELDS`]).
pub fn fields() -> Vec<&'static str> {
    let numbers = Sound::new("", "").numbers().map(|(n, _)| n);
    HEAD_FIELDS.iter().copied().chain(numbers).collect()
}

fn value_text(v: Value) -> String {
    match v {
        Value::Int(DEFAULT_INT) => "default".into(),
        Value::Int(i) => i.to_string(),
        Value::Real(r) if r.to_bits() == DEFAULT_REAL.to_bits() => "default".into(),
        Value::Real(r) if r.is_nan() => format!("0x{:08X}", r.to_bits()),
        Value::Real(r) => r.to_string(),
    }
}

/// The text form of `file`. Fails for a sound whose name a section header
/// can't hold: one with `]` or a line break.
pub fn to_text(file: &Sounds) -> Result<String, String> {
    let mut out = format!("[{HEADER}]\nversion={}\n", file.version);
    for s in &file.sounds {
        if s.name.contains([']', '\n', '\r']) {
            return Err(format!(
                "sound {:?}: a name with ']' or a line break can't be a section",
                s.name
            ));
        }
        out += &format!("\n[{}]\n", s.name);
        out += &format!("file={}\n", quote(&s.file));
        out += &format!("eax={}\n", quote(&s.eax));
        out += &format!("flags=0x{:08X}\n", s.flags);
        for (name, v) in s.numbers() {
            out += &format!("{name}={}\n", value_text(v));
        }
        if file.version >= 2 {
            let made = Reforged { name_2: s.name.clone(), file_2: s.file.clone(), unknown_3: DEFAULT_INT, unknown_5: DEFAULT_INT, unknown_12: 1, ..Reforged::default() };
            for (key, v) in reforged_text(s.reforged.as_ref().unwrap_or(&made), file.version) {
                out += &format!("{key}={v}\n");
            }
        }
    }
    Ok(out)
}

/// Is `doc` a sound file's text form: is its first section `[w3s]`?
pub fn is_sound_text(doc: &Document) -> bool {
    doc.sections.first().is_some_and(|s| s.name.text == HEADER)
}

/// What [`from_text`] read: the file when the text has no errors, and
/// every error, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub file: Option<Sounds>,
    pub errors: Vec<ParseError>,
}

/// Reads the text form back.
pub fn from_text(text: &str) -> Parsed {
    from_bni(&bni_rs::parse_text(text))
}

/// [`from_text`] of a document already parsed. Its BNI errors come first.
pub fn from_bni(doc: &Document) -> Parsed {
    let mut errors = doc.errors.clone();
    for item in &doc.preamble {
        errors.push(error(
            item_span(item),
            format!("a field outside a section: the file starts with [{HEADER}]"),
        ));
    }
    let mut file = Sounds::new();
    let Some((header, sounds)) = doc
        .sections
        .split_first()
        .filter(|(h, _)| h.name.text == HEADER)
    else {
        let span = doc
            .sections
            .first()
            .map_or(Span::new(0, 0, 0, 1), |s| s.name.span);
        errors.push(error(span, format!("the file starts with [{HEADER}]")));
        return Parsed { file: None, errors };
    };
    for item in &header.items {
        match item.key.as_ref().map(|k| k.text.trim()) {
            Some("version") => match item.value_text().trim().parse::<u32>() {
                Ok(v) if VERSIONS.contains(&v) => file.version = v,
                _ => errors.push(error(
                    item_span(item),
                    "the version is 1, 2 or 3, the ones known".to_string(),
                )),
            },
            _ => errors.push(error(
                item_span(item),
                format!("[{HEADER}] has only `version`"),
            )),
        }
    }
    let mut keys = fields();
    debug_assert_eq!(keys.len(), HEAD_FIELDS.len() + NUMBERS);
    if file.version >= 2 {
        keys.extend(REFORGED_FIELDS.iter().take(if file.version >= 3 { 13 } else { 12 }));
    }
    for section in sounds {
        let mut sound = Sound::new(section.name.text.clone(), "");
        let mut reforged = Reforged { unknown_3: DEFAULT_INT, unknown_5: DEFAULT_INT, unknown_12: 1, ..Reforged::default() };
        let (mut name_2, mut file_2) = (None, None);
        let mut seen: Vec<&str> = Vec::new();
        for item in &section.items {
            let span = item_span(item);
            let Some(key) = item.key.as_ref().map(|k| k.text.trim()) else {
                errors.push(error(span, "a field without a name"));
                continue;
            };
            if !keys.contains(&key) {
                errors.push(error(
                    span,
                    format!("no field `{key}`: a sound has {}", keys.join(", ")),
                ));
                continue;
            }
            if seen.contains(&key) {
                errors.push(error(span, format!("`{key}` is set twice")));
                continue;
            }
            seen.push(key);
            let result = match key {
                "file" => string(item).map(|s| sound.file = s),
                "eax" => string(item).map(|s| sound.eax = s),
                "flags" => one(item).and_then(flags).map(|f| sound.flags = f),
                "name_2" => string(item).map(|s| name_2 = Some(s)),
                "file_2" => string(item).map(|s| file_2 = Some(s)),
                "label" => string(item).map(|s| reforged.label = s),
                "unknown_4" => string(item).map(|s| reforged.unknown_4 = s),
                "unknown_6" => string(item).map(|s| reforged.unknown_6 = s),
                "unknown_8" => string(item).map(|s| reforged.unknown_8 = s),
                "unknown_9" => string(item).map(|s| reforged.unknown_9 = s),
                "unknown_10" => string(item).map(|s| reforged.unknown_10 = s),
                "unknown_11" => string(item).map(|s| reforged.unknown_11 = s),
                "unknown_3" | "unknown_5" | "unknown_7" | "unknown_12" => one(item).and_then(|f| number(f, false)).map(|v| {
                    let Value::Int(i) = v else { return };
                    match key {
                        "unknown_3" => reforged.unknown_3 = i,
                        "unknown_5" => reforged.unknown_5 = i,
                        "unknown_7" => reforged.unknown_7 = i,
                        _ => reforged.unknown_12 = i,
                    }
                }),
                _ => {
                    let real = sound
                        .numbers()
                        .iter()
                        .any(|(n, v)| *n == key && matches!(v, Value::Real(_)));
                    one(item).and_then(|f| number(f, real)).map(|v| {
                        sound.set_number(key, v);
                    })
                }
            };
            if let Err(m) = result {
                errors.push(match m {
                    Bad::At(e) => e,
                    Bad::Message(m) => error(span, format!("`{key}`: {m}")),
                });
            }
        }
        // Versions 2 and 3: the name and the file again, as written or
        // the sound's own.
        if file.version >= 2 {
            reforged.name_2 = name_2.unwrap_or_else(|| sound.name.clone());
            reforged.file_2 = file_2.unwrap_or_else(|| sound.file.clone());
            sound.reforged = Some(reforged);
        }
        file.sounds.push(sound);
    }
    let file = errors.is_empty().then_some(file);
    Parsed { file, errors }
}

/// Why a value is wrong: a message for its item, or an error with its own
/// place.
enum Bad {
    Message(String),
    At(ParseError),
}

impl From<&str> for Bad {
    fn from(m: &str) -> Bad {
        Bad::Message(m.into())
    }
}

fn one(item: &Item) -> Result<&Field, Bad> {
    match item.fields.as_slice() {
        [f] => Ok(f),
        _ => Err("one value".into()),
    }
}

fn string(item: &Item) -> Result<String, Bad> {
    match item.fields.as_slice() {
        [] => Ok(String::new()),
        [f] => unquote(f).map_err(Bad::At),
        _ => Err("one string: a comma goes inside the quotes".into()),
    }
}

fn flags(f: &Field) -> Result<u32, Bad> {
    let t = f.text();
    let t = t.trim();
    match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        Some(h) => u32::from_str_radix(h, 16),
        None => t.parse(),
    }
    .map_err(|_| "a whole number, 0 or more (or 0x and hex)".into())
}

/// `default`, or a number of the field's kind.
fn number(f: &Field, real: bool) -> Result<Value, Bad> {
    let t = f.text();
    let t = t.trim();
    if t == "default" {
        return Ok(if real {
            Value::Real(DEFAULT_REAL)
        } else {
            Value::Int(DEFAULT_INT)
        });
    }
    if real {
        match t.strip_prefix("0x") {
            Some(h) => u32::from_str_radix(h, 16).map(f32::from_bits).ok(),
            None => t.parse().ok(),
        }
        .map(Value::Real)
        .ok_or_else(|| "a number, or `default`".into())
    } else {
        t.parse()
            .map(Value::Int)
            .map_err(|_| "a whole number, or `default`".into())
    }
}

fn error(span: Span, message: impl Into<String>) -> ParseError {
    let end_col = if span.end_line == span.start_line {
        span.end_col.max(span.start_col + 1)
    } else {
        span.start_col + 1
    };
    ParseError {
        message: message.into(),
        line: span.start_line,
        col: span.start_col,
        end_col,
    }
}

fn item_span(item: &Item) -> Span {
    let start = item.key.as_ref().map_or(item.eq, |k| k.span);
    let end = item.fields.last().map_or(item.eq, |f| f.span);
    Span::new(start.start_line, start.start_col, end.end_line, end.end_col)
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
