//! Formatter, translator, transliteration, and glossary.

use mandailang_core::content::GLOSSARY;
use mandailang_core::runtime::BUILTINS;
use mandailang_core::syntax::KEYWORDS;
use mandailang_core::tooling::{format, to_batak_script, translate};

#[test]
fn format_indents_blocks_and_keeps_everything_else() {
    let messy = "\u{feff}\n\nkarejo f( a )\n# note\nanggo a>1   \nmulak  a\n  anggo inda\nmulak [\n1,\n2\n]\nsidung\n\n\n\nsidung\nsuratkon \"  x  \"  # end\n\n";
    let neat = "karejo f( a )\n    # note\n    anggo a>1\n        mulak  a\n    anggo inda\n        mulak [\n            1,\n            2\n        ]\n    sidung\n\nsidung\nsuratkon \"  x  \"  # end\n";
    assert_eq!(format(messy).unwrap(), neat);
    assert_eq!(format(neat).unwrap(), neat);
    assert_eq!(format("").unwrap(), "");
    assert_eq!(
        format("suratkon 1\r\nsuratkon 2").unwrap(),
        "suratkon 1\nsuratkon 2\n"
    );
}

#[test]
fn format_refuses_broken_programs() {
    assert_eq!(format("anggo tutu").unwrap_err().line, 1);
}

#[test]
fn translate_replaces_keywords_and_builtins_only() {
    let source = "anggo tutu  # anggo\n  suratkon surat(baris) + \"anggo\"\nanggo inda\nsidung\nbaen surat = 1";
    let indonesian = "jika benar  # anggo\n  tampilkan teks(baris) + \"anggo\"\njika tidak\nselesai\nbuat surat = 1";
    assert_eq!(translate(source).unwrap(), indonesian);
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
