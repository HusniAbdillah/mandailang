//! Formatter, transliteration, and glossary.

use mandailang_core::content::GLOSSARY;
use mandailang_core::runtime::BUILTINS;
use mandailang_core::syntax::{KEYWORDS, tokenize};
use mandailang_core::tooling::{format, to_batak_script};

#[test]
fn format_indents_blocks_and_keeps_everything_else() {
    let messy = "\u{feff}\n\nkarejo f( a )\n# note\nanggo a>1   \nmulak  a\n  anggo inda\nmulak [\n1,\n2\n]\nsidung\n\n\n\nsidung\ntuliskon \"  x  \"  # end\n\n";
    let neat = "karejo f( a )\n    # note\n    anggo a>1\n        mulak  a\n    anggo inda\n        mulak [\n            1,\n            2\n        ]\n    sidung\n\nsidung\ntuliskon \"  x  \"  # end\n";
    assert_eq!(format(messy).unwrap(), neat);
    assert_eq!(format(neat).unwrap(), neat);
    assert_eq!(format("").unwrap(), "");
    assert_eq!(
        format("tuliskon 1\r\ntuliskon 2").unwrap(),
        "tuliskon 1\ntuliskon 2\n"
    );
}

#[test]
fn format_knows_every_block_and_bracket() {
    let neat = "\
pake \"bantu.mdlg\"
bontuk Titik(x, y)

cubo
    baen m = {
        \"a\": [
            1
        ]
    }
    anggo sala dohot botul
        tuliskon \"\\(bahat(m))\"
    sidung
anggo sala e
    susun(m.a, karejo(x): -x)
    satiop k, v : m
        patorus
    sidung
sidung

ligi bahat(m)
cocok 1, 2
    ulaki
        m.b = [
            anggo botul: 1
            anggo inda: 2,
            karejo(x, y = 2): x
        ]
    sidung salolot sala
cocok 3
    tuliskon 3,
anggo inda
    totop A = 1
sidung
";
    let flat: Vec<_> = neat.lines().map(str::trim).collect();
    assert_eq!(format(&flat.join("\n")).unwrap(), neat);
}

#[test]
fn format_refuses_broken_programs() {
    assert_eq!(format("anggo botul").unwrap_err().line, 1);
}

/// Spellings shown in the Mandailing Wikipedia article "Uruf Tulak-tulak".
#[test]
fn script_matches_published_spellings() {
    for (latin, batak) in [
        ("horas", "ᯄᯬᯒᯚ᯲"),
        ("tondi", "ᯖᯬᯊ᯲ᯑᯪ"),
        ("madingin", "ᯔᯑᯪᯝᯪᯊ᯲"),
        ("pir", "ᯇᯪᯒ᯲"),
        ("matogu", "ᯔᯖᯬᯎᯮ"),
    ] {
        assert_eq!(to_batak_script(latin), batak, "{latin}");
    }
}

#[test]
fn script_handles_vowels_finals_and_other_text() {
    assert_eq!(to_batak_script("a i u e o"), "ᯀ ᯤ ᯥ ᯀᯩ ᯀᯬ");
    assert_eq!(to_batak_script("gordang"), "ᯎᯬᯒ᯲ᯑᯰ");
    assert_eq!(to_batak_script("anak"), "ᯀᯊᯄ᯦᯲");
    assert_eq!(to_batak_script("x = 12\\n + é"), "ᯄ᯦᯲ᯚ᯲ = 12\\n + é");
}

#[test]
fn glossary_covers_the_whole_language() {
    let words: Vec<_> = GLOSSARY.iter().map(|e| e.word).collect();
    for (keyword, _) in KEYWORDS {
        let entry = if keyword == "inda" {
            "anggo inda"
        } else {
            keyword
        };
        assert!(words.contains(&entry), "{entry}");
    }
    for (builtin, ..) in BUILTINS {
        assert!(words.contains(&builtin), "{builtin}");
    }
    assert_eq!(words.len(), KEYWORDS.len() + BUILTINS.len());
}

#[test]
fn words_of_version_1_0_still_work() {
    let kinds = |source: &str| -> Vec<_> {
        let tokens = tokenize(source).unwrap();
        tokens.into_iter().map(|token| token.kind).collect()
    };
    assert_eq!(kinds("honti\ntorus"), kinds("saima\npatorus"));
}
