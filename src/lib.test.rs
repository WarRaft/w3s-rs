use super::*;

/// Two sounds: one as World Editor makes it, one with every number set.
pub(crate) fn two() -> Sounds {
    let mut file = Sounds::new();
    file.sounds.push(Sound::new("gg_snd_AltarOfKingsWhat1", "Buildings\\Human\\AltarOfKings\\AltarOfKingsWhat1.wav"));
    let mut s = Sound::new("gg_snd_Rain", "war3mapImported\\rain, \"heavy\".mp3");
    s.eax = String::new();
    s.flags = LOOPING | MUSIC | 0x10;
    (s.fade_in, s.fade_out, s.volume, s.channel, s.unknown_2) = (12700, 0, 127, 5, 8);
    (s.pitch, s.unknown_1, s.min_distance) = (1.04, 0.0, -0.0);
    s.cone_z = f32::from_bits(0x7FC0_0001);
    file.sounds.push(s);
    file
}

#[test]
fn reads_and_writes_back() {
    let file = two();
    let bytes = file.to_bytes().unwrap();
    assert_eq!(&bytes[..8], &[1, 0, 0, 0, 2, 0, 0, 0]);
    let back = parse(&bytes).unwrap();
    assert_eq!(back, file);
    assert_eq!(back.to_bytes().unwrap(), bytes);
    // "Use default" as World Editor stores it.
    let s = &back.sounds[0];
    assert_eq!((s.volume, s.pitch.to_bits()), (-1, 0x4F80_0000));
    assert_eq!(s.flags, SOUND_3D | STOP_OUT_OF_RANGE);
}

#[test]
fn flags_and_channels() {
    assert_eq!(flag_names(0x17), ["looping", "3D sound", "stop when out of range", "imported"]);
    assert_eq!(flag_names(0x20), Vec::<&str>::new());
    assert_eq!(channel_name(-1), Some("default"));
    assert_eq!(channel_name(5), Some("Combat"));
    assert_eq!(channel_name(14), Some("Fire"));
    assert_eq!(channel_name(15), None);
}

#[test]
fn bad_files() {
    let err = |b: &[u8]| parse(b).unwrap_err().to_string();
    assert!(err(&[4, 0, 0, 0, 0, 0, 0, 0]).contains("unknown w3s version 4"));
    assert!(err(&[1, 0, 0, 0, 0xFF, 0xFF, 0, 0]).contains("doesn't fit"));
    let mut bytes = two().to_bytes().unwrap();
    bytes.push(0);
    assert!(err(&bytes).contains("1 extra byte"));
}

/// Every map's sounds read and write back to the same bytes, and through
/// the text form: `W3S_CORPUS` is a folder of `<map>/war3map.w3s`.
#[test]
#[ignore]
fn corpus() {
    let dir = std::env::var("W3S_CORPUS").expect("W3S_CORPUS");
    let (mut n, mut sounds, mut bad) = (0, 0, Vec::new());
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path().join("war3map.w3s");
        let Ok(bytes) = std::fs::read(&path) else { continue };
        n += 1;
        match parse(&bytes) {
            Ok(f) if f.to_bytes().unwrap() != bytes => bad.push(format!("{}: differs", path.display())),
            Ok(f) => {
                sounds += f.sounds.len();
                let back = text::from_text(&text::to_text(&f).unwrap());
                if back.file.map(|f| f.to_bytes().unwrap()) != Some(bytes.clone()) {
                    bad.push(format!("{}: differs through text: {:?}", path.display(), back.errors));
                }
            }
            Err(e) => bad.push(format!("{}: {e}", path.display())),
        }
    }
    println!("{n} files, {sounds} sounds");
    assert!(bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.join("\n"));
}

/// Version 3 (Reforged's World Editor): a sound's fields after its cone,
/// as a map it saved has them; read and written back, its text too.
#[test]
fn version_3_as_reforged_writes_it() {
    let mut file = Sounds { version: 3, sounds: Vec::new() };
    let mut s = Sound::new("gg_snd_DeathPactTargetBirth1", "Abilities/Spells/Undead/DeathPact/DeathPactTargetBirth1.flac");
    s.reforged = Some(Reforged { name_2: s.name.clone(), label: "DeathPactTarget".into(), file_2: s.file.clone(), unknown_3: -1, unknown_5: -1, unknown_12: 1, ..Reforged::default() });
    file.sounds.push(s);
    file.sounds.push(Sound::new("gg_snd_X", "x.wav"));
    let bytes = file.to_bytes().unwrap();
    let back = parse(&bytes).unwrap();
    assert_eq!(back.sounds[0], file.sounds[0]);
    assert_eq!(back.sounds[1].reforged.as_ref().map(|r| (r.name_2.as_str(), r.label.as_str())), Some(("gg_snd_X", "")));
    assert_eq!(back.to_bytes().unwrap(), bytes);
    let text = text::to_text(&back).unwrap();
    assert!(text.contains("label=\"DeathPactTarget\"") && text.contains("unknown_12=1"), "{text}");
    let again = text::from_text(&text);
    assert!(again.errors.is_empty(), "{:?}", again.errors);
    assert_eq!(again.file.unwrap().to_bytes().unwrap(), bytes);
    // Version 2: without `unknown_12`.
    let two = Sounds { version: 2, ..back.clone() };
    assert_eq!(parse(&two.to_bytes().unwrap()).unwrap().to_bytes().unwrap().len(), bytes.len() - 8);
}
