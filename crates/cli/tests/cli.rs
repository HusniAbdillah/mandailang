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
    let mut child = Command::new(binary)
        .args(args)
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
    let program = ["examples", "examples/pending-review", "tests/programs"]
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
    let cases: [&[&str]; 5] = [
        &["tidak-ada.mdlg"],
        &["--aneh"],
        &["fmt"],
        &["a.mdlg", "b.mdlg"],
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
    let file = temp_file("fmt.mdlg", b"anggo tutu\nsuratkon 1\nsidung");
    assert!(text(&run(MDL, &["fmt", &file], "").stdout).contains("dirapikan"));
    let neat = "anggo tutu\n    suratkon 1\nsidung\n";
    assert_eq!(fs::read_to_string(&file).unwrap(), neat);
    assert!(text(&run(MDL, &["fmt", &file], "").stdout).contains("sudah rapi"));

    let broken = temp_file("broken.mdlg", b"anggo tutu");
    assert_eq!(run(MDL, &["fmt", &broken], "").status.code(), Some(1));
    assert_eq!(fs::read_to_string(&broken).unwrap(), "anggo tutu");
}

#[test]
fn repl_keeps_state_and_survives_errors() {
    let session = "\
baen x = 2
karejo kali(n)
mulak n * x

sidung
kali(21)
suratkon tidak_ada
x = 5
kali(2) + 1
\"horas\"
baen nama = sapai \"? \"
Butet
nama
keluar
suratkon \"tidak sampai\"
";
    let out = run(MDL, &[], session);
    assert_eq!(text(&out.stdout), "42\n11\nhoras\n? Butet\n");
    assert!(text(&out.stderr).contains("MDL002"));
    assert_eq!(out.status.code(), Some(0));
}
