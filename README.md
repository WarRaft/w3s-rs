# w3s-rs

Reader and writer for Warcraft III sound files, `war3map.w3s`: the
sounds a map's Sound Editor defines (`gg_snd_*` in the map's script),
each a sound file and how it plays: 3D or not, looping, EAX setting,
volume, pitch, channel, fades, distances, cone. A library, a small CLI
and a text form for people; the [wc3-rs](../wc3-rs) editor opens `.w3s`
files as that text, and the [wc3-mcp](../wc3-mcp) server's sound tools
are built on it.

Reading and writing are exact: `to_bytes` gives back the bytes `parse`
read, and so does the text form, on every map of the game, a corpus of
custom maps and the maps in `maps/` (116 files, 4 332 sounds).

## Format

Little-endian; strings end with a NUL.

| type | field |
|---|---|
| u32 | format version: 1 (1.26 and before); 2, 3 (Reforged's World Editor: the fields after the cone below) |
| u32 | the number of sounds |
| | then each sound: |
| string | the script's variable, `gg_snd_AltarOfKingsWhat1` |
| string | the sound file, `Buildings\Human\AltarOfKings\AltarOfKingsWhat1.wav` |
| string | the EAX setting's label (`UI\SoundInfo\EAXDefs.slk`): `DefaultEAXON`, `SpellsEAX` ...; empty is the default |
| u32 | flags (below) |
| i32 × 3 | fade in rate, fade out rate, volume (0 to 127) |
| f32 | pitch |
| f32 | unknown (`unknown_1`) |
| i32 | unknown (`unknown_2`) |
| i32 | channel (below) |
| f32 × 3 | min distance, max distance, distance cutoff |
| f32 × 2 | cone inside, cone outside (angles) |
| i32 | cone outside volume |
| f32 × 3 | cone orientation: x, y, z |
| | versions 2 and 3 (`Reforged`), as HiveWE reads them (`base/sounds.ixx`): |
| string | the variable again (`name_2`) |
| string | the sound's label in `UI\SoundInfo\*.slk` (`label`): Reforged's World Editor writes `SetSoundParamsFromLabel(s, label)` of it; empty for none |
| string | the file again (`file_2`) |
| i32, string, i32, string, i32 | unknown (`unknown_3` ... `unknown_7`; `-1`, empty, `-1`, empty, `0` in every map seen) |
| string × 4 | unknown (`unknown_8` ... `unknown_11`; empty in every map seen) |
| i32 | version 3's alone: unknown (`unknown_12`; `1` in every map seen) |

**Use default.** World Editor's "use default" is stored as `-1` in an
integer field and `2^32` (`0x4F800000`, 4294967296) in a number field:
the game's own value applies (from the sound's label in
`UI\SoundInfo\*.slk`, the channel's). Almost every sound in the corpus
has most of its numbers so.

**Flags** (`FLAGS`): 0x01 looping, 0x02 3D sound (positional), 0x04
stop when out of range, 0x08 music, 0x10 imported sound. Other bits are
kept as they are.

Each flag comes with the key of World Editor's string for it
(`WESTRING_SNDPROPS_LOOPING` ...), for an editor to show the game's word.

**Channels** (`CHANNELS`, built into the game, as the flags are; the
game's names for them, in its language, are in `UI\WorldEditData.txt`
`[SoundChannels]`, which an editor shows instead):

| value | channel |
|---|---|
| -1 | default |
| 0 | General |
| 1 | Unit Selection |
| 2 | Unit Acknowledgement |
| 3 | Unit Movement |
| 4 | Unit Ready |
| 5 | Combat |
| 6 | Error |
| 7 | Music |
| 8 | User Interface |
| 9 | Looping Movement |
| 10 | Looping Ambient |
| 11 | Animations |
| 12 | Construction |
| 13 | Birth |
| 14 | Fire |

**What isn't known.** The number after the pitch and the integer before
the channel: the script World Editor writes doesn't use them. In the
corpus they're "use default", or 0 and 0, or 0 and 8 (only sounds whose
other numbers are set too). They're kept as they are.

## Library

```rust
let mut file = w3s_rs::parse(&std::fs::read("war3map.w3s")?)?;
let mut rain = w3s_rs::Sound::new("gg_snd_Rain", "Sound\\Ambient\\Rain.wav");
rain.volume = 100;
file.sounds.push(rain);
std::fs::write("war3map.w3s", file.to_bytes()?)?;
```

`Sound::new` is a sound as World Editor makes one: 3D, stopping out of
range, fades of 10, `DefaultEAXON`, every other number "use default".
`Sound::numbers` lists the number fields with their names and kinds in
file order; `Sound::set_number` sets one. Sounds compare numbers by
their bits, so a NaN equals itself. Errors are `parser_rs::BinError`,
with the byte offset.

## Text

`text::to_text` and `text::from_text`: BNI, a `[w3s]` section, then a
section per sound named after its variable, in file order.

```ini
[w3s]
version=1

[gg_snd_ArthasSummon]
file="Abilities\Spells\Undead\DarkSummoning\DarkSummoningTarget1.wav"
eax="SpellsEAX"
flags=0x00000006
fade_in=10
fade_out=10
volume=default
pitch=default
unknown_1=default
unknown_2=default
channel=default
...
cone_z=default
```

- `default` is "use default"; any number field takes it.
- The names of the EAX setting, the channel and the flags aren't in the
  text: they're for an editor to show, as the wc3-rs editor does with
  inlay hints, from the game's files (EAX settings, channels, the flags'
  strings), with the built-in English names (`CHANNELS`, `FLAGS`)
  without them.
- Strings are quoted, with escapes for what BNI can't hold
  (`bni_rs::string`); numbers are the shortest decimal that reads back as
  the same `f32`, a NaN as `0x` and its bits.
- A field left out takes `Sound::new`'s value. A variable with `]` or a
  line break can't be a section, so such a file has no text form.

## CLI

```sh
w3s-rs war3map.w3s                       # read and write back: a check
w3s-rs --list war3map.w3s                # the sounds, tab-separated
w3s-rs --text war3map.w3s                # the text form
w3s-rs --from-text map.ini war3map.w3s   # text back to a file
```

## Tests

```sh
cargo test
W3S_CORPUS=<folder of map folders> cargo test --release corpus -- --ignored
```

The corpus test reads every `<map>/war3map.w3s`, writes it back and goes
through the text form; both must give the file's bytes.
