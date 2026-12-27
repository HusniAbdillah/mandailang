//! Every error code: when it is raised, on which line, and with which hint.

mod common;

use mandailang_core::diagnostics::{Error, ErrorCode};
use mandailang_core::syntax::{parse, parse_repl};

fn error(source: &str) -> Error {
    common::run(source, "")
        .error
        .unwrap_or_else(|| panic!("expected an error from:\n{source}"))
}

#[track_caller]
fn check(source: &str, code: ErrorCode, line: u32, hint: &str) {
    let e = error(source);
    assert_eq!((e.code, e.line), (code, line), "{e}");
    assert!(e.hint.contains(hint), "hint of {e}\nlacks {hint:?}");
}

#[test]
fn message_has_code_line_meaning_and_hint() {
    let text = error("baen umur = 3\n\ntuliskon umru").to_string();
    assert_eq!(
        text,
        "Sala [MDL002] baris 3: inda adong goar \"umru\"\n  \
         Artinya: nama \"umru\" belum dibuat.\n  \
         Saran: Mungkin maksudnya umur?"
    );
}

#[test]
fn mdl001_syntax() {
    use ErrorCode::Syntax;
    // Blocks
    check("tuliskon 1\nanggo botul\n  tuliskon 2", Syntax, 2, "sidung");
    check("tuliskon 1\nsidung", Syntax, 2, "Hapus sidung");
    check("anggo inda\nsidung", Syntax, 1, "anggo inda");
    check(
        "anggo botul\nanggo inda\nanggo inda\nsidung",
        Syntax,
        3,
        "anggo inda",
    );
    check(
        "anggo botul\nanggo inda tuliskon 1\nsidung",
        Syntax,
        2,
        "baris berikutnya",
    );
    // Functions
    check(
        "anggo botul\nkarejo f()\nsidung\nsidung",
        Syntax,
        2,
        "tingkat teratas",
    );
    check("mulak 1", Syntax, 1, "tuliskon");
    check("karejo f()\nmulak\nsidung", Syntax, 2, "mulak hasil");
    check("karejo f(a, a)\nsidung", Syntax, 1, "berbeda");
    check(
        "karejo f()\nsidung\nkarejo f()\nsidung",
        Syntax,
        3,
        "nama lain",
    );
    // Expressions
    check("anggo 1 = 1\nsidung", Syntax, 1, "==");
    check("tuliskon 1 < 2 < 3", Syntax, 1, "dohot");
    check("tuliskon (1 + 2\ntuliskon 3", Syntax, 1, ")");
    check("tuliskon 1 +", Syntax, 1, "Lengkapi");
    check("baen x = sapai 1", Syntax, 1, "sapai");
    check("baen anggo = 1", Syntax, 1, "nama lain");
    // Characters
    check("tuliskon \"horas", Syntax, 1, "\"");
    check("tuliskon \"a\\q\"", Syntax, 1, "\\n");
    check("tuliskon 12abc", Syntax, 1, "12");
    check("tuliskon 1;", Syntax, 1, "satu perintah");
    check(
        "tuliskon \u{201c}horas\u{201d}",
        Syntax,
        1,
        "kutip ganda lurus",
    );
}

#[test]
fn mdl001_suggests_the_mandailing_word() {
    use ErrorCode::Syntax;
    check("print \"a\"", Syntax, 1, "tuliskon");
    check("jika botul", Syntax, 1, "anggo");
    check("suratkn 1", Syntax, 1, "tuliskon");
    check("tuliskon botul manang sala", Syntax, 1, "sanga");
}

/// Links shared before the vocabulary review still hold the old words.
#[test]
fn replaced_words_point_to_their_successors() {
    use ErrorCode::{Name, Syntax};
    check("suratkon \"Horas\"", Syntax, 1, "tuliskon");
    for (old, new) in [
        ("tutu", "botul"),
        ("gabus", "sala"),
        ("surat(1)", "tulisan"),
        ("angka(\"1\")", "angko"),
        ("acak(1, 6)", "parbaeni"),
        ("ginjang(\"a\")", "bahat"),
    ] {
        check(&format!("tuliskon {old}"), Name, 1, new);
    }
}

#[test]
fn mdl002_undefined_name() {
    use ErrorCode::Name;
    check("tuliskon a", Name, 1, "baen a");
    check("a = 1", Name, 1, "baen a");
    check("tuliskon 1\nhalo()", Name, 2, "baen halo");
    check("tuliskon panjang(\"a\")", Name, 1, "bahat");
    check("tuliskon bahat", Name, 1, "bahat(...)");
    check(
        "f()\nkarejo f()\ntuliskon x\nsidung\nbaen x = 1",
        Name,
        3,
        "",
    );
}

#[test]
fn mdl003_type_mismatch() {
    use ErrorCode::Type;
    check("tuliskon \"a\" + 1", Type, 1, "tulisan(");
    check("tuliskon \"3\" * 2", Type, 1, "angko(");
    check("tuliskon 1 < \"2\"", Type, 1, "dua angka");
    check("tuliskon -\"a\"", Type, 1, "angka");
    check("tuliskon !1", Type, 1, "botul");
    check("anggo 1\nsidung", Type, 1, "x > 0");
    check("salolot \"ya\"\nsidung", Type, 1, "x > 0");
    check("tuliskon botul dohot 1", Type, 1, "x > 0");
    check("tuliskon sala sanga \"a\"", Type, 1, "x > 0");
    check("karejo f()\nsidung\ntuliskon f()", Type, 3, "mulak");
    check("baen x = tamba([], 1)", Type, 1, "mulak");
    check("tuliskon bahat(5)", Type, 1, "bahat(");
    check("tamba(1, 1)", Type, 1, "tamba(");
    check("tuliskon angko(botul)", Type, 1, "angko(");
    check("tuliskon parbaeni(1.5, 2)", Type, 1, "parbaeni(");
    check("tuliskon parbaeni(6, 1)", Type, 1, "parbaeni(1, 6)");
    check("tuliskon [1][0.5]", Type, 1, "d[0]");
    check("tuliskon [1][\"0\"]", Type, 1, "d[0]");
    check("baen t = \"abc\"\ntuliskon t[0]", Type, 2, "kurung siku");
}

#[test]
fn mdl004_division_by_zero() {
    check(
        "baen n = 0\ntuliskon 1 / n",
        ErrorCode::DivisionByZero,
        2,
        "anggo",
    );
    check("tuliskon 1 % 0", ErrorCode::DivisionByZero, 1, "anggo");
}

#[test]
fn mdl005_arity() {
    use ErrorCode::Arity;
    check("karejo f(a)\nsidung\nf()", Arity, 3, "1 nilai");
    check("karejo f(a)\nsidung\nf(1, 2)", Arity, 3, "1 nilai");
    check("tuliskon parbaeni(1)", Arity, 1, "2 nilai");
}

#[test]
fn mdl006_index() {
    use ErrorCode::Index;
    check("baen d = [1, 2]\ntuliskon d[2]", Index, 2, "0 sampai 1");
    check("baen d = [1, 2]\nd[-1] = 3", Index, 2, "0 sampai 1");
    check("tuliskon [][0]", Index, 1, "kosong");
}

#[test]
fn mdl007_limits() {
    common::with_big_stack(|| {
        let recurse = "karejo f(n)\nanggo n == 0\nmulak 0\nsidung\nmulak f(n - 1)\nsidung\n";
        let deepest = common::run(&format!("{recurse}tuliskon f(999)"), "");
        assert_eq!(deepest.output, "0\n");
        check(
            &format!("{recurse}f(1000)"),
            ErrorCode::Limit,
            5,
            "berhenti",
        );
        check(
            "baen s = \"0123456789\"\nsalolot botul\ns = s + s\nsidung",
            ErrorCode::Limit,
            3,
            "perulangan",
        );
    });
}

#[test]
fn mdl008_input() {
    let bad = |text: &str| common::run("tuliskon 1\ntuliskon angko(sapai \"? \")", text);
    for text in ["dua", "", "1e5", "inf", "1.", ".5", "--1", "1,5"] {
        let e = bad(&format!("{text}\n")).error.unwrap();
        assert_eq!((e.code, e.line), (ErrorCode::Input, 2), "{text:?}");
    }
    assert_eq!(bad(" -12.50 \n").output, "1\n? -12.5\n");
    assert_eq!(bad("").error.unwrap().code, ErrorCode::Input);
}

/// Output from before the failing line must not be lost.
#[test]
fn earlier_lines_still_run() {
    let outcome = common::run("tuliskon 1\ntuliskon tidak_ada", "");
    assert_eq!(outcome.output, "1\n");
    assert_eq!(outcome.error.unwrap().line, 2);
}

#[test]
fn hostile_nesting_is_rejected_without_overflow() {
    let parens = format!("tuliskon {}1{}", "(".repeat(50_000), ")".repeat(50_000));
    let chain = format!("tuliskon 1{}", " + 1".repeat(50_000));
    let blocks = "anggo botul\n".repeat(50_000);
    let indexes = format!("tuliskon d{}", "[0]".repeat(50_000));
    for source in [parens, chain, blocks, indexes] {
        assert_eq!(parse(&source).unwrap_err().code, ErrorCode::Syntax);
    }
    // Deep lists built at run time must also print, compare, and drop safely.
    let outcome = common::run(
        "baen d = []\nbaen i = 0\nsalolot i < 50000\nd = [d]\ni = i + 1\nsidung\ntuliskon bahat(tulisan(d))",
        "",
    );
    assert_eq!(outcome.error, None);
}

#[test]
fn repl_recognises_unfinished_input() {
    for source in [
        "anggo botul",
        "karejo f(a)\nmulak a",
        "tuliskon (1 +",
        "baen d = [1,",
        "anggo botul\nanggo inda",
    ] {
        assert!(parse_repl(source).unwrap_err().incomplete, "{source}");
    }
    for source in ["tuliskon 1 +", "sidung", "tuliskon )", "anggo = 1"] {
        assert!(!parse_repl(source).unwrap_err().incomplete, "{source}");
    }
}
