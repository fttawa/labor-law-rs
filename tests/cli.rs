use labor_law_rs::{BOOK, article};
use std::process::Command;

fn cli(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_labor-law-rs"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

#[test]
fn read_pair_compare_and_export() {
    let a = article(38).unwrap();
    assert!(cli(&["38"]).contains(&a.read(false)));
    assert!(cli(&["run", "星期天", "--alt"]).contains(&a.read(true)));
    let both = cli(&["compare", "第三十八条"]);
    assert!(both.contains(&a.read(false)) && both.contains(&a.read(true)));
    assert_eq!(cli(&["code", "38", "--alt"]), a.program(true));
    let pair = cli(&["pair", "38"]);
    assert!(pair.contains(a.text) && pair.contains(a.note));
    assert!(cli(&["text", "38"]).contains(a.text));
    assert!(cli(&[]).contains("--alt"));
}

#[test]
fn navigation_and_entire_book() {
    let list = cli(&["list"]);
    let full = cli(&["all"]);
    for a in BOOK {
        assert!(list.contains(a.name));
        assert!(full.contains(&a.read(false)));
    }
    assert_eq!(
        cli(&["text"]).trim(),
        include_str!("../data/劳动法.txt")
            .trim()
            .replace("\r\n", "\n")
    );
    assert!(cli(&["list", "第四章"]).contains("星期天"));
    assert!(cli(&["find", "rust:by_ref"]).contains(".by_ref()"));
    assert!(cli(&["trail", "小满的自行车"]).contains("哪天教我骑车"));
}

#[test]
fn reject_unknown_numbers_and_missing_choices() {
    for args in [
        &["0"][..],
        &["108"],
        &["compare", "1"],
        &["run", "1", "--alt"],
        &["find", ""],
        &["trail", "80"],
        &["code"],
        &["38", "no"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_labor-law-rs"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
}
