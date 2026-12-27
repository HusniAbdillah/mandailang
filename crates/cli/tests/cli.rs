//! Runs the real binaries.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const MDL: &str = env!("CARGO_BIN_EXE_mdl");
const MANDAILANG: &str = env!("CARGO_BIN_EXE_mandailang");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(binary: &str, args: &[&str], input: &str) -> Output {
    run_in(&root(), binary, args, input)
}

fn run_in(folder: &Path, binary: &str, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(binary)
        .args(args)
        .current_dir(folder)
        .env("MANDAILANG_SEED", "7")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program may exit without reading its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn temp_file(name: &str, content: &[u8]) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, content).unwrap();
    path.to_str().unwrap().to_string()
}

/// An empty folder for one test, with these files in it.
fn temp_folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    for (file, content) in files {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    folder
}

#[test]
fn programs_match_their_expected_output() {
    // Starting processes dominates the time, so start them side by side.
    std::thread::scope(|scope| {
        for entry in fs::read_dir(root().join("tests/expected")).unwrap() {
            scope.spawn(move || check_program(&entry.unwrap().path()));
        }
    });
}

fn check_program(expected: &Path) {
    let name = expected.file_stem().unwrap().to_str().unwrap();
    let program = ["examples", "tests/programs", "tests/problems"]
        .iter()
        .map(|d| root().join(d).join(format!("{name}.mdlg")))
        .find(|p| p.exists())
        .unwrap_or_else(|| panic!("no program for {name}"));
    let input = fs::read_to_string(root().join(format!("tests/input/{name}.in")));

    let out = run(
        MDL,
        &[program.to_str().unwrap()],
        &input.unwrap_or_default(),
    );
    let mut actual = text(&out.stdout);
    let failed = !out.stderr.is_empty();
    if failed {
        actual += &format!("--- error ---\n{}", text(&out.stderr));
    }
    assert_eq!(actual, fs::read_to_string(expected).unwrap(), "{name}");
    assert_eq!(out.status.code(), Some(i32::from(failed)), "{name}");
}

#[test]
fn version_and_poda_work_under_both_names() {
    for binary in [MDL, MANDAILANG] {
        let version = run(binary, &["--version"], "");
        assert_eq!(
            text(&version.stdout),
            format!("mandailang {}\n", env!("CARGO_PKG_VERSION"))
        );
        let poda = text(&run(binary, &["poda"], "").stdout);
        for word in [
            "rohamu",
            "pamatangmu",
            "parabitonmu",
            "bagasmu",
            "pakaranganmu",
        ] {
            assert!(poda.contains(&format!("Paias {word}")), "{poda}");
        }
        assert!(poda.contains("Sumber:"));
    }
}

#[test]
fn wrong_usage_exits_with_2() {
    let utf16 = temp_file("utf16.mdlg", b"\xff\xfes\0");
    let unsampled = temp_file("unsampled.mdlg", b"tuliskon 1");
    let cases: [&[&str]; 6] = [
        &["tidak-ada.mdlg"],
        &["--aneh"],
        &["fmt"],
        &["uji"],
        &["uji", &unsampled],
        &[&utf16],
    ];
    for args in cases {
        let out = run(MDL, args, "");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(!out.stderr.is_empty() && out.stdout.is_empty(), "{args:?}");
    }
}

#[test]
fn fmt_rewrites_the_file_once() {
    let file = temp_file("fmt.mdlg", b"anggo botul\ntuliskon 1\nsidung");
    assert!(text(&run(MDL, &["fmt", &file], "").stdout).contains("dirapikan"));
    let neat = "anggo botul\n    tuliskon 1\nsidung\n";
    assert_eq!(fs::read_to_string(&file).unwrap(), neat);
    assert!(text(&run(MDL, &["fmt", &file], "").stdout).contains("sudah rapi"));

    let broken = temp_file("broken.mdlg", b"anggo botul");
    assert_eq!(run(MDL, &["fmt", &broken], "").status.code(), Some(1));
    assert_eq!(fs::read_to_string(&broken).unwrap(), "anggo botul");
}

#[test]
fn repl_keeps_state_and_survives_errors() {
    let session = "\
baen x = 2
karejo kali(n)
mulak n * x

sidung
kali(21)
tuliskon tidak_ada
x = 5
kali(2) + 1
\"horas\"
baen nama = sapai \"? \"
Butet
nama
keluar
tuliskon \"tidak sampai\"
";
    let out = run(MDL, &[], session);
    assert_eq!(text(&out.stdout), "42\n11\nhoras\n? Butet\n");
    assert!(text(&out.stderr).contains("MDL002"));
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn programs_use_other_files() {
    let folder = temp_folder(
        "modules",
        &[
            (
                "main.mdlg",
                "pake \"alat/hitung.mdlg\"\npake \"alat/bentuk.mdlg\"\ntuliskon luas(Kotak(2, 3)), BATAS\nluas(1)",
            ),
            (
                "alat/hitung.mdlg",
                "pake \"bentuk.mdlg\"\nbaen BATAS = 10\nkarejo luas(k)\n    mulak k.p * k.l\nsidung\n",
            ),
            ("alat/bentuk.mdlg", "bontuk Kotak(p, l)\n"),
            (
                "lingkar.mdlg",
                "pake \"lingkar.mdlg\"\ntuliskon \"sekali\"\n",
            ),
            ("hilang.mdlg", "tuliskon 1\npake \"tidak-ada.mdlg\"\n"),
            ("rusak.mdlg", "pake \"alat/salah.mdlg\"\n"),
            ("alat/salah.mdlg", "\nanggo\n"),
            (
                "bentrok.mdlg",
                "pake \"alat/bentuk.mdlg\"\nkarejo Kotak()\nsidung\n",
            ),
        ],
    );
    let run = |file: &str| run_in(&folder, MDL, &[file], "");

    // The name of the other file is part of an error in it.
    let main = run("main.mdlg");
    assert_eq!(text(&main.stdout), "6 10\n");
    let error = text(&main.stderr);
    assert!(error.contains("hitung.mdlg baris 4"), "{error}");

    assert_eq!(text(&run("lingkar.mdlg").stdout), "sekali\n");
    let error = text(&run("hilang.mdlg").stderr);
    assert!(
        error.contains("MDL010") && error.contains("baris 2"),
        "{error}"
    );
    let error = text(&run("rusak.mdlg").stderr);
    assert!(
        error.contains("MDL001") && error.contains("salah.mdlg baris 2"),
        "{error}"
    );
    let error = text(&run("bentrok.mdlg").stderr);
    assert!(
        error.contains("MDL001") && error.contains("Kotak"),
        "{error}"
    );
}

#[test]
fn programs_read_and_write_files() {
    let program = "\
baen nama = args()
simpan(nama[0], \"satu\\ndua\\n\")
tuliskon sarak(trim(baca(nama[0])), \"\\n\"), bahat(nama), nama[1]
cubo
    baca(\"tidak-ada.txt\")
anggo sala e
    tuliskon e.kode
sidung
simpan(\"tidak/ada/folder.txt\", 1)
";
    let folder = temp_folder("files", &[("main.mdlg", program)]);
    let out = run_in(&folder, MDL, &["main.mdlg", "hasil.txt", "--x y"], "");
    assert_eq!(text(&out.stdout), "[\"satu\", \"dua\"] 2 --x y\nMDL010\n");
    let error = text(&out.stderr);
    assert!(
        error.contains("MDL010") && error.contains("baris 9"),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(folder.join("hasil.txt")).unwrap(),
        "satu\ndua\n"
    );
}

#[test]
fn uji_compares_with_samples() {
    let program = "baen n = angko(sapai \"\")\ntuliskon 10 // n";
    let folder = temp_folder(
        "samples",
        &[
            ("bagi.mdlg", program),
            ("bagi1.in", "2\n"),
            ("bagi1.out", "5  \n\n"),
            ("bagi2.in", "3\n"),
            ("bagi2.out", "4\n"),
            ("bagi10.in", "0\n"),
            ("bagi10.out", "0\n"),
            // Belongs to another program, or has no answer.
            ("bagian1.in", ""),
            ("bagian1.out", ""),
            ("bagi3.in", "1\n"),
            ("benar/a.in", "5\n"),
            ("benar/a.out", "2"),
        ],
    );
    let out = run_in(&folder, MDL, &["uji", "bagi.mdlg"], "");
    let output = text(&out.stdout);
    let verdicts: Vec<_> = output.lines().filter(|l| l.contains("milidetik")).collect();
    assert_eq!(verdicts.len(), 3, "{output}");
    for (line, verdict) in verdicts
        .iter()
        .zip(["bagi1: benar", "bagi2: salah", "bagi10: salah"])
    {
        assert!(line.starts_with(verdict), "{output}");
    }
    assert!(
        output.contains("Beda di baris 1\n  Seharusnya: 4\n  Hasilnya:   3"),
        "{output}"
    );
    assert!(output.contains("MDL004"), "{output}");
    assert!(text(&out.stderr).contains("1 dari 3 contoh benar"));
    assert_eq!(out.status.code(), Some(1));

    let out = run_in(&folder, MDL, &["uji", "bagi.mdlg", "benar"], "");
    assert!(text(&out.stdout).contains("1 dari 1 contoh benar"));
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn repl_handles_blocks_that_are_not_finished() {
    let session = "\
cubo
tolak(\"batal\")
anggo sala e
tuliskon e.pesan
sidung
bontuk Titik(x, y)
baen p = Titik(1, 2)
p.x += 5
p
baen f = karejo(a): a * p.x
f(7)
";
    let out = run(MDL, &[], session);
    assert_eq!(text(&out.stdout), "batal\nTitik(x: 6, y: 2)\n42\n");
    assert_eq!(text(&out.stderr), "");
}

/// What the C++ code does is tested in the core.
#[test]
fn cpp_prints_one_file() {
    let folder = temp_folder(
        "cpp",
        &[
            (
                "main.mdlg",
                "pake \"alat/bagi.mdlg\"\ntuliskon bagi(6, 2)\n",
            ),
            (
                "alat/bagi.mdlg",
                "karejo bagi(a, b)\n    mulak a / b\nsidung\n",
            ),
            ("file.mdlg", "tuliskon 1\ntuliskon baca(\"a.txt\")\n"),
        ],
    );
    let run = |args: &[&str]| run_in(&folder, MDL, args, "");

    let out = run(&["cpp", "main.mdlg"]);
    let code = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(code.contains("V f_bagi(") && code.contains("int main("));
    assert!(code.contains("\"alat/bagi.mdlg\""), "it knows the files");

    let out = run(&["cpp", "file.mdlg"]);
    let error = text(&out.stderr);
    assert_eq!((out.status.code(), text(&out.stdout)), (Some(1), "".into()));
    assert!(
        error.contains("baris 2") && error.contains("baca"),
        "{error}"
    );
    assert_eq!(run(&["cpp"]).status.code(), Some(2));
}
