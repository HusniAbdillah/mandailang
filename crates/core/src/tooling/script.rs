//! Transliterates Latin text to the Mandailing form of the Batak script.
//!
//! Letters follow section 7.5 of the Unicode proposal N3320R. The spelling of
//! closed syllables follows examples from the Mandailing Wikipedia. See
//! `docs/VOCABULARY.md` for the sources and open questions.

const VOWEL_KILLER: char = '\u{1BF2}';
const FINAL_NG: char = '\u{1BF0}';
const LETTER_A: &str = "\u{1BC0}";

/// Longest spellings first, so that `ng` wins over `n`.
const CONSONANTS: [(&str, &str); 24] = [
    ("ng", "\u{1BDD}"),
    ("ny", "\u{1BE0}"),
    ("h", "\u{1BC4}"),
    ("k", "\u{1BC4}\u{1BE6}"),
    ("b", "\u{1BC5}"),
    ("p", "\u{1BC7}"),
    ("n", "\u{1BCA}"),
    ("w", "\u{1BCB}"),
    ("g", "\u{1BCE}"),
    ("j", "\u{1BD0}"),
    ("d", "\u{1BD1}"),
    ("r", "\u{1BD2}"),
    ("m", "\u{1BD4}"),
    ("t", "\u{1BD6}"),
    ("s", "\u{1BDA}"),
    ("c", "\u{1BDA}\u{1BE6}"),
    ("y", "\u{1BDB}"),
    ("l", "\u{1BDE}"),
    // The script has no letters for these loanword sounds.
    ("f", "\u{1BC7}"),
    ("v", "\u{1BC7}"),
    ("z", "\u{1BD0}"),
    ("q", "\u{1BC4}\u{1BE6}"),
    ("x", "\u{1BC4}\u{1BE6}\u{1BF2}\u{1BDA}"),
    ("'", ""),
];

/// Letters without a counterpart, digits, and punctuation pass through.
pub fn to_batak_script(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut rest = lower.as_str();
    let mut out = String::with_capacity(text.len() * 3);

    while let Some(c) = rest.chars().next() {
        if c == '\\' {
            // Keep string escapes such as \n readable.
            let end = rest.char_indices().nth(2).map_or(rest.len(), |(i, _)| i);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if let Some((latin, letter)) = CONSONANTS.iter().find(|(l, _)| rest.starts_with(l)) {
            rest = &rest[latin.len()..];
            match rest.chars().next().and_then(vowel_sign) {
                Some(sign) => {
                    out.push_str(letter);
                    out.push_str(sign);
                    rest = &rest[1..];
                }
                None if *latin == "ng" => out.push(FINAL_NG),
                None if letter.is_empty() => {}
                None => {
                    out.push_str(letter);
                    out.push(VOWEL_KILLER);
                }
            }
            continue;
        }
        match c {
            'i' => out.push('\u{1BE4}'),
            'u' => out.push('\u{1BE5}'),
            _ => match vowel_sign(c) {
                Some(sign) => {
                    out.push_str(LETTER_A);
                    out.push_str(sign);
                }
                None => out.push(c),
            },
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}

fn vowel_sign(c: char) -> Option<&'static str> {
    Some(match c {
        'a' => "",
        'e' => "\u{1BE9}",
        'i' => "\u{1BEA}",
        'o' => "\u{1BEC}",
        'u' => "\u{1BEE}",
        _ => return None,
    })
}
