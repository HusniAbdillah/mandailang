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
    check("anggo inda anggo botul\nsidung", Syntax, 1, "anggo inda");
    check(
        "anggo sala\nanggo inda\nanggo inda anggo botul\nsidung",
        Syntax,
        3,
        "anggo inda",
    );
    check("anggo botul:\nsidung", Syntax, 1, "Hapus \":\"");
    check("// catatan", Syntax, 1, "#");
    // Loops
    check("tuliskon 1\nganop x : [1]\ntuliskon x", Syntax, 2, "sidung");
    check("ganop x [1]\nsidung", Syntax, 1, "ganop x : list");
    check("ganop : [1]\nsidung", Syntax, 1, "ganop x : list");
    check("ganop i : 1..\nsidung", Syntax, 1, "Lengkapi");
    check("honti", Syntax, 1, "perulangan");
    check("ganop x : [1]\nsidung\ntorus", Syntax, 3, "perulangan");
    check("baen a, a = [1, 2]", Syntax, 1, "berbeda");
    check("baen d = 1..3", Syntax, 1, "ganop");
    check("baen d = [1]\nd[0..1] = 2", Syntax, 2, "ganop");
    // Functions
    check(
        "anggo botul\nkarejo f()\nsidung\nsidung",
        Syntax,
        2,
        "ke luar blok",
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
    check("baen t = sapai(\"? \")", Syntax, 1, "sapai");
    check("baen anggo = 1", Syntax, 1, "nama lain");
    // Characters
    check("tuliskon \"horas", Syntax, 1, "\"");
    check("tuliskon \"a\\q\"", Syntax, 1, "\\n");
    check("tuliskon 12abc", Syntax, 1, "12");
    check("tuliskon 1.", Syntax, 1, "3.5");
    check(
        "tuliskon 9223372036854775808",
        Syntax,
        1,
        "9223372036854775807",
    );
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
    check("untuk i : 0..3", Syntax, 1, "ganop");
    check("break", Syntax, 1, "honti");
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
    check("baen x = tamba([], 1)", Type, 1, "baris sendiri");
    check("tuliskon bahat(5)", Type, 1, "bahat(");
    check("tamba(1, 1)", Type, 1, "tamba(");
    check("tuliskon angko(botul)", Type, 1, "angko(");
    check("tuliskon parbaeni(1.5, 2)", Type, 1, "parbaeni(");
    check("tuliskon parbaeni(6, 1)", Type, 1, "parbaeni(1, 6)");
    check("tuliskon (-4) ** 0.5", Type, 1, "akarnya");
    check("tuliskon [0] * -1", Type, 1, "0 atau lebih");
    check("tuliskon 3 * [0]", Type, 1, "[0] * 5");
    check("ganop i : 5\nsidung", Type, 1, "0..n");
    check("ganop i : 0..2.5\nsidung", Type, 1, "0..9");
    check("baen a, b = 5", Type, 1, "sarak");
    check("susun([1, \"a\"])", Type, 1, "sejenis");
    check("tuliskon menek(1, botul)", Type, 1, "sejenis");
    check("tuliskon godang(1)", Type, 1, "godang(3, 5)");
    check("tuliskon sarak(35)", Type, 1, "sarak(");
    check("tuliskon padomu(\"a\")", Type, 1, "padomu(");
    check("tuliskon angko([botul])", Type, 1, "angko(");
    check("tuliskon [1][0.5]", Type, 1, "d[0]");
    check("tuliskon [1][\"0\"]", Type, 1, "d[0]");
    check("tuliskon 12[0]", Type, 1, "kurung siku");
    check("baen t = \"abc\"\nt[0] = \"d\"", Type, 2, "sarak(");
}

#[test]
fn mdl004_division_by_zero() {
    check(
        "baen n = 0\ntuliskon 1 / n",
        ErrorCode::DivisionByZero,
        2,
        "anggo",
    );
    for source in ["1 % 0", "1 // 0", "0.5 / 0", "0 ** -1"] {
        let source = format!("tuliskon {source}");
        check(&source, ErrorCode::DivisionByZero, 1, "anggo");
    }
}

#[test]
fn mdl005_arity() {
    use ErrorCode::Arity;
    check("karejo f(a)\nsidung\nf()", Arity, 3, "1 nilai");
    check("karejo f(a)\nsidung\nf(1, 2)", Arity, 3, "1 nilai");
    check("tuliskon parbaeni(1)", Arity, 1, "2 nilai");
    check("tuliskon sarak()", Arity, 1, "1 atau 2 nilai");
    check("tuliskon menek()", Arity, 1, "paling sedikit 1");
    check("baen a, b = [1, 2, 3]", Arity, 1, "banyaknya nama");
}

#[test]
fn mdl006_index() {
    use ErrorCode::Index;
    check("baen d = [1, 2]\ntuliskon d[2]", Index, 2, "0 sampai 1");
    check("baen d = [1, 2]\nd[-1] = 3", Index, 2, "0 sampai 1");
    check("tuliskon [][0]", Index, 1, "kosong");
    check("tuliskon \"horas\"[5]", Index, 1, "0 sampai 4");
    check("tuliskon [1, 2][0..3]", Index, 1, "[0..2]");
    check("tuliskon \"horas\"[3..1]", Index, 1, "lebih kecil");
    check("tuliskon menek([])", Index, 1, "bahat(list)");
}

#[test]
fn mdl007_limits() {
    let recurse = "karejo f(n)\nanggo n == 0\nmulak 0\nsidung\nmulak f(n - 1)\nsidung\n";
    let deepest = common::run_product(&format!("{recurse}tuliskon f(99999)"), "");
    assert_eq!(deepest.output, "0\n");
    let deeper = common::run_product(&format!("{recurse}f(100000)"), "");
    let e = deeper.error.unwrap();
    assert_eq!((e.code, e.line), (ErrorCode::Limit, 5));
    common::with_big_stack(move || {
        check(
            &format!("{recurse}f(1000)"),
            ErrorCode::Limit,
            5,
            "berhenti",
        );
    });

    use ErrorCode::Limit;
    let grow = "baen s = \"0123456789\"\nsalolot botul\ns = s + s\nsidung";
    check(grow, Limit, 3, "perulangan");
    check("baen d = [0] * 10000001", Limit, 1, "perulangan");
    check("baen d = [[0] * 5000] * 5000", Limit, 1, "perulangan");
    // Whole numbers are exact or an error, never rounded.
    let max = i64::MAX;
    for source in [
        format!("tuliskon {max} + 1"),
        format!("baen x = {max}\nx += 1"),
        format!("tuliskon -{max} - 2"),
        "tuliskon 3037000500 * 3037000500".into(),
        "tuliskon 2 ** 63".into(),
        "tuliskon angko(\"9223372036854775808\")".into(),
        "tuliskon 10.5 ** 400".into(),
    ] {
        let lines = source.lines().count() as u32;
        check(&source, Limit, lines, "pakai %");
    }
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
