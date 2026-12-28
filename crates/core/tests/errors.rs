//! Every error code: when it is raised, on which line, and with which hint.

mod common;

use mandailang_core::diagnostics::{Error, ErrorCode};
use mandailang_core::syntax::{Sources, parse, parse_repl};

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
    check(
        "tuliskon 1\nsatiop x : [1]\ntuliskon x",
        Syntax,
        2,
        "sidung",
    );
    check("satiop x [1]\nsidung", Syntax, 1, "satiop x : list");
    check("satiop : [1]\nsidung", Syntax, 1, "satiop x : list");
    check("satiop i : 1..\nsidung", Syntax, 1, "Lengkapi");
    check("saima", Syntax, 1, "perulangan");
    check("satiop x : [1]\nsidung\ntorus", Syntax, 3, "perulangan");
    check("baen a, a = [1, 2]", Syntax, 1, "berbeda");
    check("baen d = 1..3", Syntax, 1, "satiop");
    check("baen d = [1]\nd[0..1] = 2", Syntax, 2, "satiop");
    // Handling errors
    check("cubo\nsidung", Syntax, 1, "anggo sala e");
    check("cubo\ntuliskon 1", Syntax, 1, "sidung");
    check("anggo sala e\nsidung", Syntax, 1, "cubo");
    check(
        "cubo\nanggo botul\nanggo sala e\nsidung",
        Syntax,
        3,
        "sidung",
    );
    check("cubo 1\nanggo sala e\nsidung", Syntax, 1, "");
    // Shapes, unnamed functions, and other files
    check("bontuk T", Syntax, 1, "bontuk T()");
    check("bontuk T(a, a)", Syntax, 1, "berbeda");
    check("bontuk f(a)\nkarejo f()\nsidung", Syntax, 2, "nama lain");
    check(
        "anggo botul\nbontuk T(a)\nsidung",
        Syntax,
        2,
        "ke luar blok",
    );
    check("baen f = karejo(x) x", Syntax, 1, "karejo(x): x * 2");
    check("baen f = karejo x: x", Syntax, 1, "karejo(x): x * 2");
    check("anggo botul\npake \"a\"\nsidung", Syntax, 2, "awal file");
    check("pake bantu", Syntax, 1, "pake \"");
    // Maps, sets, and text with values
    check("baen m = {1: 2, 3}", Syntax, 1, "{\"a\": 1");
    check("baen m = {1, 2\nbaen x = 1", Syntax, 1, "\"}\"");
    check("anggo botul {\n}", Syntax, 1, "sidung");
    check("tuliskon \"\\(1\"", Syntax, 1, "baen");
    check("tuliskon \"\\(1\n)\"", Syntax, 1, "baris yang sama");
    check("tuliskon \"\\(1 2)\"", Syntax, 1, "satu perintah");
    check("tuliskon \"\\()\"", Syntax, 1, "Lengkapi");
    check("tuliskon \"\\x\"", Syntax, 1, "\\n");
    // Assignments
    check(
        "baen a = 1\nbaen b = 2\na, b += 1, 2",
        Syntax,
        3,
        "a, b = b, a",
    );
    check("f() = 1", Syntax, 1, "baen");
    check("(1).x", Syntax, 1, "");
    check("baen t = 1\nt.x", Syntax, 2, "tuliskon");
    check("baen x = 1\nbaen y = x++", Syntax, 2, "baris sendiri");
    check("baen x = 1\n++x", Syntax, 2, "x++");
    check("baen y = botul ? 1 : 2", Syntax, 1, "anggo inda");
    check("tuliskon botul && sala", Syntax, 1, "dohot");
    check("tuliskon botul || sala", Syntax, 1, "sanga");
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
    check("untuk i : 0..3", Syntax, 1, "satiop");
    check("ganop i : 0..3", Syntax, 1, "satiop");
    check("break", Syntax, 1, "saima");
    check("tuliskon botul manang sala", Syntax, 1, "sanga");
}

/// These have a Mandailing name, but people arrive with the English one.
#[test]
fn familiar_function_names_point_to_ours() {
    for (familiar, ours) in [
        ("set([1])", "lugut"),
        ("copy([1])", "tiru"),
        ("reverse([1])", "balik"),
        ("round(1.5)", "hibul"),
        ("date(0)", "ari"),
        ("[1].reverse()", "balik"),
    ] {
        let hint = format!("Mungkin maksudnya {ours}?");
        check(&format!("tuliskon {familiar}"), ErrorCode::Name, 1, &hint);
    }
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
    check("bahat = 1", Name, 1, "baen bahat");
    check("karejo f()\nsidung\nf += 1", Name, 3, "baen f");
    check("bontuk T(x, y)\ntuliskon T(1, 2).z", Name, 2, "x, y");
    check("bontuk T(x)\nT(1).z = 2", Name, 2, "Isi T adalah x");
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
    check("tuliskon 1 < \"2\"", Type, 1, "jenisnya sama");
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
    check("satiop i : 5\nsidung", Type, 1, "0..n");
    check("satiop i : 0..2.5\nsidung", Type, 1, "0..9");
    check("baen a, b = 5", Type, 1, "sarak");
    check("susun([1, \"a\"])", Type, 1, "sejenis");
    check("tuliskon menek(1, botul)", Type, 1, "sejenis");
    check("tuliskon godang(1)", Type, 1, "godang(3, 5)");
    check("tuliskon sarak(35)", Type, 1, "sarak(");
    check("tuliskon padomu(5)", Type, 1, "padomu(");
    check("tuliskon angko([botul])", Type, 1, "angko(");
    check("tuliskon [1][0.5]", Type, 1, "d[0]");
    check("tuliskon [1][\"0\"]", Type, 1, "d[0]");
    check("tuliskon 12[0]", Type, 1, "kurung siku");
    check("baen t = \"abc\"\nt[0] = \"d\"", Type, 2, "sarak(");
    // Maps, sets, and heaps
    check("tuliskon {{}: 1}", Type, 1, "list yang berisi");
    check("tuliskon {1, lugut()}", Type, 1, "list yang berisi");
    check("tamba(heap(), [karejo(): 1])", Type, 1, "list yang berisi");
    check("tamba({}, 1)", Type, 1, "m[\"kunci\"]");
    check("apus([1], 1)", Type, 1, "buat(d, i)");
    check("tuliskon {1, 2}[0]", Type, 1, "kurung siku");
    check("tuliskon map([1])", Type, 1, "map([[");
    check("tuliskon lugut(5)", Type, 1, "lugut([");
    check("tuliskon {1} + {2}", Type, 1, "");
    check("tuliskon {1} < {2}", Type, 1, "jenisnya sama");
    check("tuliskon itoru(5, 1)", Type, 1, "itoru(lugut(");
    check("tuliskon itoru([1, \"a\"], 1)", Type, 1, "sejenis");
    check("satiop a, b : [1]\nsidung", Type, 1, "sarak");
    // Records and functions
    check("tuliskon 5 .x", Type, 1, ".x()");
    check("baen x = 5\ntuliskon x(1)", Type, 2, "pakai *");
    check("baen x = \"a\"\nx()", Type, 2, "karejo");
    check("tuliskon [1][0](2)", Type, 1, "pakai *");
    check(
        "baen f = karejo(d): tamba(d, 1)\ntuliskon f([])",
        Type,
        2,
        "baris sendiri",
    );
    check("gonti([1], karejo(x): tamba([], x))", Type, 1, "");
    check("tuliskon pili(5, karejo(x): botul)", Type, 1, "pili(");
    check("tuliskon pili([1], 5)", Type, 1, "");
    check("susun(\"abc\", ord)", Type, 1, "susun(");
    check(
        "susun([1, 2], karejo(x): [x, \"a\", {}][x])",
        Type,
        1,
        "sejenis",
    );
    // Bits
    check("tuliskon 1.5 & 2", Type, 1, "hibul(");
    check("tuliskon botul | sala", Type, 1, "dohot dan sanga");
    check("tuliskon 1 << 64", Type, 1, "0 sampai 63");
    check("tuliskon 1 >> -1", Type, 1, "0 sampai 63");
    check("tuliskon ~\"a\"", Type, 1, "!");
    // Text and numbers
    check("tuliskon ord(\"ab\")", Type, 1, "ord(");
    check("tuliskon chr(-1)", Type, 1, "chr(97)");
    check("tuliskon tulisan(1.5, 21)", Type, 1, "tulisan(3.14159, 2)");
    check("tuliskon tulisan(\"a\", 2)", Type, 1, "tulisan(3.14159, 2)");
    check("tuliskon sqrt(-1)", Type, 1, "0 atau lebih");
    check("tuliskon log(0)", Type, 1, "lebih dari 0");
    check("tuliskon gonti(\"a\", \"\", \"b\")", Type, 1, "gonti(");
    check("tuliskon etong([\"a\"])", Type, 1, "etong(");
    check("tuliskon jalaki(5, 5)", Type, 1, "jalaki(");
    check("tuliskon json(jalaki)", Type, 1, "JSON");
    check("tuliskon ari(\"hari ini\")", Type, 1, "sannari()");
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
fn constants_keep_their_value() {
    use ErrorCode::Syntax;
    check("totop A = 1\nA = 2", Syntax, 2, "baen A");
    check("totop A = 1\nA += 2", Syntax, 2, "baen A");
    check(
        "totop A, B = 1, 2\nbaen c = 0\nc, B = 1, 2",
        Syntax,
        3,
        "baen B",
    );
    check("karejo f()\nA++\nsidung\ntotop A = 1", Syntax, 2, "baen A");
    check(
        "satiop i : 0..2\ntotop B = i\nB = 3\nsidung",
        Syntax,
        3,
        "baen B",
    );
    check("totop A = 1\nbaen A = 2", Syntax, 2, "nama lain");
    check("baen A = 1\ntotop A = 2", Syntax, 2, "nama lain");
    check("totop A", Syntax, 1, "totop A = nilai");
    // Inner blocks and functions may have variables of the same name.
    for program in [
        "totop A = 1\nanggo botul\nbaen A = 2\nA = 3\nsidung",
        "totop A = 1\nkarejo f(A)\nA = 2\nsidung",
        "totop A = 1\nsatiop A : 0..2\nA = 2\nsidung",
        "totop A = 1\ncubo\ntolak(1)\nanggo sala A\nA = 2\nsidung",
        "satiop i : 0..2\ntotop A = i\nsidung\nbaen A = 1\nA = 2",
    ] {
        assert!(common::run(program, "").error.is_none(), "{program}");
    }
}

#[test]
fn repl_remembers_constants() {
    let mut sources = Sources::default();
    let mut enter = |source: &str| parse_repl(source, None, &mut sources).map(|_| ());
    enter("totop A = 1").unwrap();
    assert!(enter("A = 2").is_err());
    assert!(enter("karejo f()\nA = 2\nsidung").is_err());
    // A new line may create it again.
    enter("baen A = 2").unwrap();
    enter("A = 3").unwrap();
    enter("totop A = 4").unwrap();
    assert!(enter("A = 5").is_err());
}

#[test]
fn unfinished_choices_and_loops() {
    use ErrorCode::Syntax;
    check("ulaki\ntuliskon 1\nsidung", Syntax, 3, "sidung salolot");
    check("ulaki 3\nsidung salolot sala", Syntax, 1, "");
    check("ligi 3\ntuliskon 1\nsidung", Syntax, 1, "cocok");
    check("cocok 1", Syntax, 1, "ligi");
    check(
        "ligi 3\ncocok 1\nanggo inda\ncocok 2\nsidung",
        Syntax,
        4,
        "ligi",
    );
    check("ligi 3\ncocok 1:\nsidung", Syntax, 2, "Hapus \":\"");
    check("ligi 3\ncocok 1", Syntax, 2, "sidung");
    check("ligi 3\ncocok 1\nsaima\nsidung", Syntax, 3, "perulangan");
    check("ligi 3\ncocok [1]..2\nsidung", ErrorCode::Type, 2, "");
    check("karejo f(a = 1, b)\nsidung", Syntax, 1, "paling akhir");
    check("bontuk T(a = 1)", Syntax, 1, "karejo");
    check("tuliskon anggo botul: 1", Syntax, 1, "anggo inda");
    check("tuliskon anggo botul 1", Syntax, 1, "anggo inda");
    check(
        "tuliskon anggo botul: 1 anggo inda 2",
        Syntax,
        1,
        "anggo inda",
    );
    check(
        "tuliskon anggo 1: 2 anggo inda: 3",
        ErrorCode::Type,
        1,
        "x > 0",
    );
    check("tuliskon asin(2)", ErrorCode::Type, 1, "-1 sampai 1");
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
    check("baen a = 1\na, a = 1, 2, 3", Arity, 2, "banyaknya nama");
    check("satiop a, b : [[1]]\nsidung", Arity, 1, "banyaknya nama");
    check("bontuk T(x)\ntuliskon T()", Arity, 2, "1 nilai");
    check("karejo f(a, b = 1)\nsidung\nf()", Arity, 3, "1 atau 2");
    check(
        "karejo f(a = 1, b = 2, c = 3)\nsidung\nf(1, 2, 3, 4)",
        Arity,
        3,
        "0 sampai 3",
    );
    check("tuliskon (karejo(a, b = a): b)()", Arity, 1, "1 atau 2");
    check("tuliskon (karejo(a): a)()", Arity, 1, "1 nilai");
    check("tuliskon pili([1])", Arity, 1, "2 nilai");
    check("tuliskon gonti([1])", Arity, 1, "2 atau 3 nilai");
    check("tuliskon gonti([1], karejo(): 1)", Arity, 1, "0 nilai");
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
    check("tuliskon {\"a\": 1}[\"b\"]", Index, 1, "adong(");
    check("baen m = {}\nm.x += 1", Index, 2, "isi(");
    check("buat({}, 1)", Index, 1, "adong(");
    check("buat([])", Index, 1, "bahat(list)");
    check("buat(heap())", Index, 1, "bahat(list)");
    check("buat([1], 1)", Index, 1, "0 sampai 0");
    check("tamba([1], 2, 9)", Index, 1, "");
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
    check("tuliskon 1 << 63", Limit, 1, "pakai %");
    check("tuliskon exp(1000)", Limit, 1, "pakai %");
    check("tuliskon ari(10 ** 15)", Limit, 1, "1970");
    let cycle = "baen d = []\ntamba(d, d)\n";
    for use_of_it in ["tiru(d)", "json(d)", "{d}", "[d] * 2"] {
        check(&format!("{cycle}tuliskon {use_of_it}"), Limit, 3, "");
    }
    let twins = format!("{cycle}baen e = []\ntamba(e, e)\ntuliskon d == e");
    check(&twins, Limit, 5, "");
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

#[test]
fn invalid_json_is_an_input_error() {
    for text in [
        "",
        "[1,",
        "[1 2]",
        "{1: 2}",
        "{'a': 1}",
        "01x",
        "nul",
        "[1]]",
        "-",
        "1.",
        "\\\"\\\\x\\\"",
        "\\\"a",
    ] {
        check(
            &format!("parse_json(\"{text}\")"),
            ErrorCode::Input,
            1,
            "koma",
        );
    }
}

#[test]
fn mdl009_refused() {
    let e = error("karejo f()\ntolak(\"habis \\(1 + 1)\")\nsidung\nf()");
    assert_eq!(
        (e.code, e.line, &*e.message),
        (ErrorCode::Refused, 2, "habis 2")
    );
}

/// Only the command line may touch files.
#[test]
fn mdl010_files() {
    use ErrorCode::File;
    check("tuliskon baca(\"a.txt\")", File, 1, "mdl");
    check("simpan(\"a.txt\", 1)", File, 1, "mdl");
    check("tuliskon 1\npake \"a.mdlg\"", File, 2, "mdl");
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
    for (open, close) in [("{", "}"), ("{1: ", "}"), ("karejo(): ", ""), ("f(", ")")] {
        let source = format!("tuliskon {}1{}", open.repeat(50_000), close.repeat(50_000));
        assert_eq!(parse(&source).unwrap_err().code, ErrorCode::Syntax);
    }
    // Deep lists built at run time must also print, compare, and drop safely.
    let outcome = common::run(
        "baen d = []\nbaen i = 0\nsalolot i < 50000\nd = [d]\ni = i + 1\nsidung\ntuliskon bahat(tulisan(d))",
        "",
    );
    assert_eq!(outcome.error, None);
    for wrap in ["{1: d}", "T(d)", "bungkus(d)"] {
        let outcome = common::run(
            &format!(
                "bontuk T(x)\nkarejo bungkus(d)\nmulak karejo(): d\nsidung\nbaen d = 0\nsatiop i : 0..50000\nd = {wrap}\nsidung\nd = 0"
            ),
            "",
        );
        assert_eq!(outcome.error, None);
    }
}

#[test]
fn repl_recognises_unfinished_input() {
    for source in [
        "anggo botul",
        "karejo f(a)\nmulak a",
        "tuliskon (1 +",
        "baen d = [1,",
        "anggo botul\nanggo inda",
        "cubo\ntuliskon 1",
        "cubo\nanggo sala e",
        "baen m = {1: 2,",
        "ulaki\ntuliskon 1",
        "ligi 3\ncocok 1",
        "ligi 3\ncocok 1\nanggo inda",
        "ligi 3",
    ] {
        assert!(
            parse_repl(source, None, &mut Sources::default())
                .unwrap_err()
                .incomplete,
            "{source}"
        );
    }
    for source in ["tuliskon 1 +", "sidung", "tuliskon )", "anggo = 1"] {
        assert!(
            !parse_repl(source, None, &mut Sources::default())
                .unwrap_err()
                .incomplete,
            "{source}"
        );
    }
}
