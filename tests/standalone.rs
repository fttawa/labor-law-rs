//! Run with `cargo test --test standalone -- --ignored --nocapture`.
use labor_law_rs::BOOK;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn compile(dir: &Path, source: &str, stem: &str) -> PathBuf {
    let input = dir.join(format!("{stem}.rs"));
    let program = dir.join(format!("{stem}{}", env::consts::EXE_SUFFIX));
    fs::write(&input, source).unwrap();
    let build = Command::new("rustc")
        .env("TEMP", dir)
        .env("TMP", dir)
        .args(["--edition=2024", "-Dwarnings", "-Cdebuginfo=0"])
        .arg(&input)
        .arg("-o")
        .arg(&program)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{stem}\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    fs::remove_file(input).unwrap();
    let pdb = dir.join(format!("{stem}.pdb"));
    if pdb.is_file() {
        fs::remove_file(pdb).unwrap();
    }
    program
}

fn read(exe: &Path, args: &[&str]) -> String {
    let result = Command::new(exe).args(args).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .unwrap()
        .trim_end()
        .replace("\r\n", "\n")
}

#[test]
#[ignore = "逐篇独立编译，每种选择均与单文件版及库对照"]
fn every_export_and_both_editions_agree() {
    let dir = env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| PathBuf::from("target"), PathBuf::from)
        .join("article-tests")
        .join(std::process::id().to_string());
    fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    let book = compile(&dir, include_str!("../dist/劳动法.rs"), "book");
    let mut total = 0;
    for a in BOOK {
        let n = a.number.to_string();
        assert_eq!(
            read(&book, &[&n, "--text"]),
            format!("{}　{}", a.label, a.text)
        );
        for &alt in if a.choices.is_some() {
            &[false, true][..]
        } else {
            &[false][..]
        } {
            let args = if alt {
                vec![n.as_str(), "--alt"]
            } else {
                vec![n.as_str()]
            };
            let stem = format!("article_{:03}_{}", a.number, u8::from(alt));
            let exe = compile(&dir, &a.program(alt), &stem);
            let expected = a.read(alt);
            assert_eq!(read(&exe, &[]), expected, "{stem}");
            assert_eq!(
                read(&book, &args),
                format!("{}　{}\n\n{expected}", a.label, a.name),
                "{stem}"
            );
            fs::remove_file(exe).unwrap();
            total += 1;
        }
        if a.number % 20 == 0 || a.number == BOOK.len() {
            eprintln!("{} 条，{} 个独立程序", a.number, total);
        }
    }
    assert_eq!(total, 168);
    fs::remove_file(book).unwrap();
    fs::remove_dir(dir).unwrap();
}
