//! Reader and writer for Warcraft III sound files, `war3map.w3s`: the
//! sounds a map's Sound Editor defines (`gg_snd_*` in the map's script),
//! each a sound file with how it plays: 3D, looping, volume, pitch,
//! channel, distances, cone.
//!
//! ```no_run
//! let bytes = std::fs::read("war3map.w3s").unwrap();
//! let file = w3s_rs::parse(&bytes).unwrap();
//! for s in &file.sounds {
//!     println!("{}: {}", s.name, s.file);
//! }
//! assert_eq!(file.to_bytes().unwrap(), bytes);
//! ```
//!
//! Reading and writing are exact: `to_bytes` gives back the bytes `parse`
//! read. The format is described in the README. For people, a file has a
//! text form ([`text`]).

pub mod text;

use parser_rs::bin::{Reader, Writer};
pub use parser_rs::{BinError, BinResult};

/// The format version a new file is: World Editor's of 1.26 and before.
pub const VERSION: u32 = 1;

/// The versions read and written: 1, and Reforged's 2 and 3 (a sound's
/// [`Reforged`] fields after its cone).
pub const VERSIONS: std::ops::RangeInclusive<u32> = 1..=3;

/// What an integer field stores for World Editor's "use default": the
/// game's own value (the sound's label in `UI\SoundInfo\*.slk`, the
/// channel's) applies.
pub const DEFAULT_INT: i32 = -1;

/// What a number field stores for "use default": 2^32
/// (`0x4F800000`).
pub const DEFAULT_REAL: f32 = 4_294_967_296.0;

/// [`Sound::flags`]: the sound loops.
pub const LOOPING: u32 = 0x1;
/// It's a 3D sound, heard from where it plays.
pub const SOUND_3D: u32 = 0x2;
/// A 3D sound that stops when out of range.
pub const STOP_OUT_OF_RANGE: u32 = 0x4;
/// It's music.
pub const MUSIC: u32 = 0x8;
/// An imported sound.
pub const IMPORTED: u32 = 0x10;

/// The flags, by bit: each with an English name and the key of World
/// Editor's string for it (`UI\WorldEditStrings.txt`), for an editor to
/// show in the game's language. Other bits are kept as they are.
pub const FLAGS: [(u32, &str, &str); 5] = [
    (LOOPING, "looping", "WESTRING_SNDPROPS_LOOPING"),
    (SOUND_3D, "3D sound", "WESTRING_SNDPROPS_3DSOUND"),
    (STOP_OUT_OF_RANGE, "stop when out of range", "WESTRING_SNDPROPS_STOPOOR"),
    (MUSIC, "music", "WESTRING_SNE_MUSIC"),
    (IMPORTED, "imported", "WESTRING_SNE_IMPORTED"),
];

/// The sound channels, built into the game: [`Sound::channel`]'s
/// values and their English names. `-1` is "use default". The game's
/// own names, in its language, are in `UI\WorldEditData.txt`
/// `[SoundChannels]`.
pub const CHANNELS: [(i32, &str); 16] = [
    (-1, "default"),
    (0, "General"),
    (1, "Unit Selection"),
    (2, "Unit Acknowledgement"),
    (3, "Unit Movement"),
    (4, "Unit Ready"),
    (5, "Combat"),
    (6, "Error"),
    (7, "Music"),
    (8, "User Interface"),
    (9, "Looping Movement"),
    (10, "Looping Ambient"),
    (11, "Animations"),
    (12, "Construction"),
    (13, "Birth"),
    (14, "Fire"),
];

/// The name of channel `n` ([`CHANNELS`]).
pub fn channel_name(n: i32) -> Option<&'static str> {
    CHANNELS.iter().find(|(c, _)| *c == n).map(|(_, name)| *name)
}

/// The names of the flags set in `flags` ([`FLAGS`]), in bit order.
pub fn flag_names(flags: u32) -> Vec<&'static str> {
    FLAGS
        .iter()
        .filter(|(bit, _, _)| flags & bit != 0)
        .map(|(_, name, _)| *name)
        .collect()
}

/// One sound, as World Editor's Sound Editor shows it. Each number may
/// hold [`DEFAULT_INT`] or [`DEFAULT_REAL`].
#[derive(Debug, Clone)]
pub struct Sound {
    /// The script's variable, `gg_snd_AltarOfKingsWhat1`.
    pub name: String,
    /// The sound file, `Buildings\Human\AltarOfKings\AltarOfKingsWhat1.wav`.
    pub file: String,
    /// The EAX setting's label (`UI\SoundInfo\EAXDefs.slk`):
    /// `DefaultEAXON`, `CombatSoundsEAX` ...
    pub eax: String,
    /// [`LOOPING`], [`SOUND_3D`], [`STOP_OUT_OF_RANGE`], [`MUSIC`],
    /// [`IMPORTED`]; other bits are kept as they are.
    pub flags: u32,
    pub fade_in: i32,
    pub fade_out: i32,
    /// 0 to 127.
    pub volume: i32,
    pub pitch: f32,
    /// Stored after the pitch; what it is isn't known.
    pub unknown_1: f32,
    /// Stored before the channel; what it is isn't known.
    pub unknown_2: i32,
    /// One of [`CHANNELS`].
    pub channel: i32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub distance_cutoff: f32,
    pub cone_inside: f32,
    pub cone_outside: f32,
    pub cone_outside_volume: i32,
    pub cone_x: f32,
    pub cone_y: f32,
    pub cone_z: f32,
    /// Versions 2 and 3: the fields after the cone (`None` in version 1).
    pub reforged: Option<Reforged>,
}

/// A sound's fields after its cone in versions 2 and 3 (Reforged's World
/// Editor), in file order, as HiveWE reads them (`base/sounds.ixx`). What
/// a name says is known from maps that editor saved (the script it made
/// of them: `SetSoundParamsFromLabel(s, label)`); the rest are numbered,
/// what they are not known.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reforged {
    /// The variable again (`gg_snd_WaterWavesLoop1`), in every map seen.
    pub name_2: String,
    /// The sound's label in `UI\SoundInfo\*.slk` (`DeathPactTarget`), its
    /// parameters taken from there; empty for none.
    pub label: String,
    /// The file again, in every map seen.
    pub file_2: String,
    pub unknown_3: i32,
    pub unknown_4: String,
    pub unknown_5: i32,
    pub unknown_6: String,
    pub unknown_7: i32,
    pub unknown_8: String,
    pub unknown_9: String,
    pub unknown_10: String,
    pub unknown_11: String,
    /// Version 3's alone (1 in every map seen).
    pub unknown_12: i32,
}

/// A field's value, for the text form and tools.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Int(i32),
    Real(f32),
}

impl Sound {
    /// A sound for `file`, named `name`, every number "use default", 3D and
    /// stopping out of range as World Editor makes one, with its default
    /// EAX setting.
    pub fn new(name: impl Into<String>, file: impl Into<String>) -> Sound {
        Sound {
            name: name.into(),
            file: file.into(),
            eax: "DefaultEAXON".into(),
            flags: SOUND_3D | STOP_OUT_OF_RANGE,
            fade_in: 10,
            fade_out: 10,
            volume: DEFAULT_INT,
            pitch: DEFAULT_REAL,
            unknown_1: DEFAULT_REAL,
            unknown_2: DEFAULT_INT,
            channel: DEFAULT_INT,
            min_distance: DEFAULT_REAL,
            max_distance: DEFAULT_REAL,
            distance_cutoff: DEFAULT_REAL,
            cone_inside: DEFAULT_REAL,
            cone_outside: DEFAULT_REAL,
            cone_outside_volume: DEFAULT_INT,
            cone_x: DEFAULT_REAL,
            cone_y: DEFAULT_REAL,
            cone_z: DEFAULT_REAL,
            reforged: None,
        }
    }

    /// The number fields after the flags, in file order, with their names.
    pub fn numbers(&self) -> [(&'static str, Value); NUMBERS] {
        use Value::{Int, Real};
        [
            ("fade_in", Int(self.fade_in)),
            ("fade_out", Int(self.fade_out)),
            ("volume", Int(self.volume)),
            ("pitch", Real(self.pitch)),
            ("unknown_1", Real(self.unknown_1)),
            ("unknown_2", Int(self.unknown_2)),
            ("channel", Int(self.channel)),
            ("min_distance", Real(self.min_distance)),
            ("max_distance", Real(self.max_distance)),
            ("distance_cutoff", Real(self.distance_cutoff)),
            ("cone_inside", Real(self.cone_inside)),
            ("cone_outside", Real(self.cone_outside)),
            ("cone_outside_volume", Int(self.cone_outside_volume)),
            ("cone_x", Real(self.cone_x)),
            ("cone_y", Real(self.cone_y)),
            ("cone_z", Real(self.cone_z)),
        ]
    }

    /// Sets the number field `name` ([`numbers`](Self::numbers)); `false`
    /// when there's no such field or the value's kind is the other one.
    pub fn set_number(&mut self, name: &str, value: Value) -> bool {
        match (name, value) {
            ("fade_in", Value::Int(v)) => self.fade_in = v,
            ("fade_out", Value::Int(v)) => self.fade_out = v,
            ("volume", Value::Int(v)) => self.volume = v,
            ("pitch", Value::Real(v)) => self.pitch = v,
            ("unknown_1", Value::Real(v)) => self.unknown_1 = v,
            ("unknown_2", Value::Int(v)) => self.unknown_2 = v,
            ("channel", Value::Int(v)) => self.channel = v,
            ("min_distance", Value::Real(v)) => self.min_distance = v,
            ("max_distance", Value::Real(v)) => self.max_distance = v,
            ("distance_cutoff", Value::Real(v)) => self.distance_cutoff = v,
            ("cone_inside", Value::Real(v)) => self.cone_inside = v,
            ("cone_outside", Value::Real(v)) => self.cone_outside = v,
            ("cone_outside_volume", Value::Int(v)) => self.cone_outside_volume = v,
            ("cone_x", Value::Real(v)) => self.cone_x = v,
            ("cone_y", Value::Real(v)) => self.cone_y = v,
            ("cone_z", Value::Real(v)) => self.cone_z = v,
            _ => return false,
        }
        true
    }
}

/// How many number fields a sound has ([`Sound::numbers`]).
pub const NUMBERS: usize = 16;

/// Numbers compare by their bits, so a NaN equals itself and equal sounds
/// write equal bytes.
impl PartialEq for Sound {
    fn eq(&self, other: &Sound) -> bool {
        let bits = |v: &Value| match v {
            Value::Int(i) => *i as u32,
            Value::Real(r) => r.to_bits(),
        };
        (&self.name, &self.file, &self.eax, self.flags, &self.reforged) == (&other.name, &other.file, &other.eax, other.flags, &other.reforged)
            && self
                .numbers()
                .iter()
                .zip(other.numbers())
                .all(|(a, b)| bits(&a.1) == bits(&b.1))
    }
}

/// A whole `war3map.w3s`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sounds {
    /// One of [`VERSIONS`].
    pub version: u32,
    pub sounds: Vec<Sound>,
}

impl Default for Sounds {
    fn default() -> Sounds {
        Sounds::new()
    }
}

impl Sounds {
    pub fn new() -> Sounds {
        Sounds {
            version: VERSION,
            sounds: Vec::new(),
        }
    }

    /// The file's bytes.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        if !VERSIONS.contains(&self.version) {
            return Err(BinError::new(
                0,
                format!("unknown w3s version {}", self.version),
            ));
        }
        let mut w = Writer::new();
        w.u32(self.version);
        w.count(self.sounds.len())?;
        for s in &self.sounds {
            w.cstr(&s.name)?;
            w.cstr(&s.file)?;
            w.cstr(&s.eax)?;
            w.u32(s.flags);
            for (_, v) in &s.numbers() {
                match v {
                    Value::Int(i) => w.i32(*i),
                    Value::Real(r) => w.f32(*r),
                }
            }
            if self.version >= 2 {
                // A sound of version 1's in a file of 2 or 3: its name and
                // file again, no label.
                let made;
                let r = match &s.reforged {
                    Some(r) => r,
                    None => {
                        made = Reforged { name_2: s.name.clone(), file_2: s.file.clone(), unknown_3: -1, unknown_5: -1, unknown_12: 1, ..Reforged::default() };
                        &made
                    }
                };
                w.cstr(&r.name_2)?;
                w.cstr(&r.label)?;
                w.cstr(&r.file_2)?;
                w.i32(r.unknown_3);
                w.cstr(&r.unknown_4)?;
                w.i32(r.unknown_5);
                w.cstr(&r.unknown_6)?;
                w.i32(r.unknown_7);
                for t in [&r.unknown_8, &r.unknown_9, &r.unknown_10, &r.unknown_11] {
                    w.cstr(t)?;
                }
                if self.version >= 3 {
                    w.i32(r.unknown_12);
                }
            }
        }
        Ok(w.into_bytes())
    }
}

/// The smallest a sound can be: three empty strings, the flags and the
/// numbers.
const MIN_SOUND: usize = 3 + 17 * 4;

/// Reads a `war3map.w3s`. Every byte must be read.
pub fn parse(bytes: &[u8]) -> BinResult<Sounds> {
    let mut r = Reader::new(bytes);
    let version = r.u32()?;
    if !VERSIONS.contains(&version) {
        return Err(BinError::new(
            0,
            format!("unknown w3s version {version} (1, 2 and 3 are the ones known)"),
        ));
    }
    let sounds = r.list(MIN_SOUND, |r| {
        let mut s = Sound::new(r.cstr()?, r.cstr()?);
        s.eax = r.cstr()?;
        s.flags = r.u32()?;
        let kinds: Vec<(&str, bool)> = s.numbers()
            .iter()
            .map(|(n, v)| (*n, matches!(v, Value::Real(_))))
            .collect();
        for (name, real) in kinds {
            let value = if real {
                Value::Real(r.f32()?)
            } else {
                Value::Int(r.i32()?)
            };
            s.set_number(name, value);
        }
        if version >= 2 {
            let mut f = Reforged { name_2: r.cstr()?, label: r.cstr()?, file_2: r.cstr()?, ..Reforged::default() };
            f.unknown_3 = r.i32()?;
            f.unknown_4 = r.cstr()?;
            f.unknown_5 = r.i32()?;
            f.unknown_6 = r.cstr()?;
            f.unknown_7 = r.i32()?;
            f.unknown_8 = r.cstr()?;
            f.unknown_9 = r.cstr()?;
            f.unknown_10 = r.cstr()?;
            f.unknown_11 = r.cstr()?;
            if version >= 3 {
                f.unknown_12 = r.i32()?;
            }
            s.reforged = Some(f);
        }
        Ok(s)
    })?;
    r.finish()?;
    Ok(Sounds { version, sounds })
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
