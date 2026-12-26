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
    let text = error("baen umur = 3\n\nsuratkon umru").to_string();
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
    check("suratkon 1\nanggo tutu\n  suratkon 2", Syntax, 2, "sidung");
    check("suratkon 1\nsidung", Syntax, 2, "Hapus sidung");
    check("anggo inda\nsidung", Syntax, 1, "anggo inda");
    check(
        "anggo tutu\nanggo inda\nanggo inda\nsidung",
        Syntax,
        3,
        "anggo inda",
    );
    check(
        "anggo tutu\nanggo inda suratkon 1\nsidung",
        Syntax,
        2,
        "baris berikutnya",
    );
    // Functions
    check(
        "anggo tutu\nkarejo f()\nsidung\nsidung",
        Syntax,
        2,
        "tingkat teratas",
    );
    check("mulak 1", Syntax, 1, "suratkon");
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
    check("suratkon 1 < 2 < 3", Syntax, 1, "dohot");
    check("suratkon (1 + 2\nsuratkon 3", Syntax, 1, ")");
    check("suratkon 1 +", Syntax, 1, "Lengkapi");
    check("baen x = sapai 1", Syntax, 1, "sapai");
    check("baen anggo = 1", Syntax, 1, "nama lain");
    // Characters
    check("suratkon \"horas", Syntax, 1, "\"");
    check("suratkon \"a\\q\"", Syntax, 1, "\\n");
    check("suratkon 12abc", Syntax, 1, "12");
    check("suratkon 1;", Syntax, 1, "satu perintah");
    check(
        "suratkon \u{201c}horas\u{201d}",
        Syntax,
        1,
        "kutip ganda lurus",
    );
}

#[test]
fn mdl001_suggests_the_mandailing_word() {
    use ErrorCode::Syntax;
    check("print \"a\"", Syntax, 1, "suratkon");
    check("jika tutu", Syntax, 1, "anggo");
    check("suratkn 1", Syntax, 1, "suratkon");
    check("suratkon tutu manang gabus", Syntax, 1, "sanga");
}

#[test]
fn mdl002_undefined_name() {
    use ErrorCode::Name;
    check("suratkon a", Name, 1, "baen a");
    check("a = 1", Name, 1, "baen a");
    check("suratkon 1\nhalo()", Name, 2, "baen halo");
    check("suratkon panjang(\"a\")", Name, 1, "ginjang");
    check("suratkon ginjang", Name, 1, "ginjang(...)");
    check(
        "f()\nkarejo f()\nsuratkon x\nsidung\nbaen x = 1",
        Name,
        3,
        "",
    );
}

#[test]
fn mdl003_type_mismatch() {
    use ErrorCode::Type;
    check("suratkon \"a\" + 1", Type, 1, "surat(");
    check("suratkon \"3\" * 2", Type, 1, "angka(");
    check("suratkon 1 < \"2\"", Type, 1, "dua angka");
    check("suratkon -\"a\"", Type, 1, "angka");
    check("suratkon !1", Type, 1, "tutu");
    check("anggo 1\nsidung", Type, 1, "x > 0");
    check("salolot \"ya\"\nsidung", Type, 1, "x > 0");
    check("suratkon tutu dohot 1", Type, 1, "x > 0");
    check("suratkon gabus sanga \"a\"", Type, 1, "x > 0");
    check("karejo f()\nsidung\nsuratkon f()", Type, 3, "mulak");
    check("baen x = tamba([], 1)", Type, 1, "mulak");
    check("suratkon ginjang(5)", Type, 1, "ginjang(");
    check("tamba(1, 1)", Type, 1, "tamba(");
    check("suratkon angka(tutu)", Type, 1, "angka(");
    check("suratkon acak(1.5, 2)", Type, 1, "acak(");
    check("suratkon acak(6, 1)", Type, 1, "acak(1, 6)");
    check("suratkon [1][0.5]", Type, 1, "d[0]");
    check("suratkon [1][\"0\"]", Type, 1, "d[0]");
    check("baen t = \"abc\"\nsuratkon t[0]", Type, 2, "kurung siku");
}

#[test]
fn mdl004_division_by_zero() {
    check(
        "baen n = 0\nsuratkon 1 / n",
        ErrorCode::DivisionByZero,
        2,
        "anggo",
    );
    check("suratkon 1 % 0", ErrorCode::DivisionByZero, 1, "anggo");
}

#[test]
fn mdl005_arity() {
    use ErrorCode::Arity;
    check("karejo f(a)\nsidung\nf()", Arity, 3, "1 nilai");
    check("karejo f(a)\nsidung\nf(1, 2)", Arity, 3, "1 nilai");
    check("suratkon acak(1)", Arity, 1, "2 nilai");
}

#[test]
fn mdl006_index() {
    use ErrorCode::Index;
    check("baen d = [1, 2]\nsuratkon d[2]", Index, 2, "0 sampai 1");
    check("baen d = [1, 2]\nd[-1] = 3", Index, 2, "0 sampai 1");
    check("suratkon [][0]", Index, 1, "kosong");
}

#[test]
fn mdl007_limits() {
    common::with_big_stack(|| {
        let recurse = "karejo f(n)\nanggo n == 0\nmulak 0\nsidung\nmulak f(n - 1)\nsidung\n";
        let deepest = common::run(&format!("{recurse}suratkon f(999)"), "");
        assert_eq!(deepest.output, "0\n");
        check(
            &format!("{recurse}f(1000)"),
            ErrorCode::Limit,
            5,
            "berhenti",
        );
        check(
            "baen s = \"0123456789\"\nsalolot tutu\ns = s + s\nsidung",
            ErrorCode::Limit,
            3,
            "perulangan",
        );
    });
}

#[test]
fn mdl008_input() {
    let bad = |text: &str| common::run("suratkon 1\nsuratkon angka(sapai \"? \")", text);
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
    let outcome = common::run("suratkon 1\nsuratkon tidak_ada", "");
    assert_eq!(outcome.output, "1\n");
    assert_eq!(outcome.error.unwrap().line, 2);
}

#[test]
fn hostile_nesting_is_rejected_without_overflow() {
    let parens = format!("suratkon {}1{}", "(".repeat(50_000), ")".repeat(50_000));
    let chain = format!("suratkon 1{}", " + 1".repeat(50_000));
    let blocks = "anggo tutu\n".repeat(50_000);
    let indexes = format!("suratkon d{}", "[0]".repeat(50_000));
    for source in [parens, chain, blocks, indexes] {
        assert_eq!(parse(&source).unwrap_err().code, ErrorCode::Syntax);
    }
    // Deep lists built at run time must also print, compare, and drop safely.
    let outcome = common::run(
        "baen d = []\nbaen i = 0\nsalolot i < 50000\nd = [d]\ni = i + 1\nsidung\nsuratkon ginjang(surat(d))",
        "",
    );
    assert_eq!(outcome.error, None);
}

#[test]
fn repl_recognises_unfinished_input() {
    for source in [
        "anggo tutu",
        "karejo f(a)\nmulak a",
        "suratkon (1 +",
        "baen d = [1,",
        "anggo tutu\nanggo inda",
    ] {
        assert!(parse_repl(source).unwrap_err().incomplete, "{source}");
    }
    for source in ["suratkon 1 +", "sidung", "suratkon )", "anggo = 1"] {
        assert!(!parse_repl(source).unwrap_err().incomplete, "{source}");
    }
}
