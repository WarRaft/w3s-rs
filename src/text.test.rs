use super::*;
use crate::tests::two;

fn back(text: &str) -> Sounds {
    let p = from_text(text);
    assert_eq!(p.errors, vec![], "{text}");
    p.file.unwrap()
}

#[test]
fn text_reads_back_to_the_same_bytes() {
    let file = two();
    let text = to_text(&file).unwrap();
    assert_eq!(back(&text).to_bytes().unwrap(), file.to_bytes().unwrap());
    assert!(text.starts_with("[w3s]\nversion=1\n\n[gg_snd_AltarOfKingsWhat1]\nfile=\"Buildings\\Human\\AltarOfKings\\AltarOfKingsWhat1.wav\"\neax=\"DefaultEAXON\"\nflags=0x00000006\nfade_in=10\nfade_out=10\nvolume=default\npitch=default\n"), "{text}");
    for line in [
        "file=\"war3mapImported\\rain, \"\\u{22}\"heavy\"\\u{22}\".mp3\"\neax=\"\"\nflags=0x00000019\n",
        "volume=127\npitch=1.04\nunknown_1=0\nunknown_2=8\nchannel=5\nmin_distance=-0\nmax_distance=default\n",
        "cone_z=0x7FC00001\n",
    ] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    assert!(is_sound_text(&bni_rs::parse(&text)));
}

#[test]
fn left_out_fields_take_world_editors_values() {
    let f = back("[w3s]\n[gg_snd_A]\nfile=\"a.wav\"\nvolume=100\n");
    let s = &f.sounds[0];
    assert_eq!((s.file.as_str(), s.volume, s.eax.as_str()), ("a.wav", 100, "DefaultEAXON"));
    assert_eq!(s.pitch, DEFAULT_REAL);
}

#[test]
fn errors_in_the_text() {
    let p = from_text("[w3s]\nversion=4\n[gg_snd_A]\nvolume=1.5\npitch=x\nflags=-1\nloud=1\nvolume=2\nfile=\"a\",\"b\"\n");
    assert!(p.file.is_none());
    let e: Vec<String> = p.errors.iter().map(|e| format!("{}: {}", e.line, e.message)).collect();
    let want = [
        "2: the version is 1, 2 or 3",
        "4: `volume`: a whole number, or `default`",
        "5: `pitch`: a number, or `default`",
        "6: `flags`: a whole number",
        "7: no field `loud`",
        "8: `volume` is set twice",
        "9: `file`: one string",
    ];
    assert_eq!(e.len(), want.len(), "{e:#?}");
    for (got, want) in e.iter().zip(want) {
        assert!(got.starts_with(want), "{got} / {want}");
    }
    assert_eq!(fields().len(), 19);
}
