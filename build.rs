//! 只解析本项目的两种单行函数签名，按条号把手写函数与法条配对。
use std::{collections::HashSet, env, fmt::Write, fs, path::PathBuf};

fn numeral(n: usize) -> String {
    let digits = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    match n {
        0..=9 => digits[n].to_owned(),
        10..=99 => format!(
            "{}十{}",
            if n < 20 { "" } else { digits[n / 10] },
            if n.is_multiple_of(10) {
                ""
            } else {
                digits[n % 10]
            }
        ),
        100 => "一百".into(),
        101..=107 => format!("一百零{}", digits[n - 100]),
        _ => panic!("条号超出本书范围"),
    }
}

fn read(path: &str) -> String {
    println!("cargo:rerun-if-changed={path}");
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path} {e}"))
        .replace("\r\n", "\n")
}

fn main() {
    let law = read("data/劳动法.txt");
    let mut index = String::from("pub static BOOK: &[Article] = &[\n");
    let mut runner = String::from("fn run(number:usize,alt:bool)->String{match number{\n");
    let mut seen = HashSet::new();
    let mut number = 0;
    let mut chapters = 0;
    for chapter in law.trim().split("# ").skip(1) {
        chapters += 1;
        let mut blocks = chapter.trim().split("\n\n");
        let (ordinal, name) = blocks.next().unwrap().split_once('　').unwrap();
        assert_eq!(ordinal, format!("第{}章", numeral(chapters)));
        let path = format!("src/chapters/{name}.rs");
        let file = read(&path);
        let mut snippets = file.trim().split("\n\n/// 第");
        for (i, block) in blocks.enumerate() {
            number += 1;
            let (label, text) = block.split_once('　').expect("条号与正文间需要全角空格");
            assert_eq!(label, format!("第{}条", numeral(number)));
            let part = snippets
                .next()
                .unwrap_or_else(|| panic!("{path} 缺少{label}"));
            let entry = if i == 0 {
                part.to_owned()
            } else {
                format!("/// 第{part}")
            };
            let (docs, body) = entry
                .split_once("\npub fn ")
                .unwrap_or_else(|| panic!("{label} 缺少独立函数"));
            let code = format!("pub fn {body}");
            let mut comments = docs.lines().map(|s| s.strip_prefix("/// ").unwrap());
            let (id, title) = comments
                .next()
                .unwrap()
                .split_once('　')
                .expect("条号与标题");
            assert_eq!(label, id, "{path} 条号不匹配");
            let note = comments.next().expect("需要一行代码旁注");
            let choices = comments
                .next()
                .map(|s| s.split_once(" | ").expect("两个分支名请用 | 分隔"));
            assert!(comments.next().is_none());
            assert!(seen.insert(title.to_owned()), "重复函数 {title}");
            let signature = body.lines().next().unwrap();
            let args = signature
                .strip_prefix(title)
                .and_then(|s| s.strip_prefix('('))
                .and_then(|s| s.strip_suffix(") -> String {"))
                .unwrap_or_else(|| panic!("{path} {label} 请检查函数名和返回值"));
            if choices.is_some() {
                assert!(args.ends_with(": bool"), "{label} 应接受一个布尔值");
            } else {
                assert!(args.is_empty(), "{label} 缺少分支名");
            }
            let call_arg = if choices.is_some() { "alt" } else { "" };
            let position = file.find(&code).unwrap();
            let line = file[..position].lines().count() + 1;
            writeln!(runner, "{number}=>chapters::{name}::{title}({call_arg}),").unwrap();
            writeln!(index,"Article{{number:{number},chapter:{chapters},ordinal:{ordinal:?},heading:{name:?},label:{label:?},name:{title:?},note:{note:?},choices:{choices:?},text:{text:?},source:{code:?},line:{line}}},").unwrap();
        }
        assert!(snippets.next().is_none(), "{path} 有多余条文");
    }
    assert_eq!((chapters, number), (13, 107));
    runner.push_str("_=>String::new()}}\n");
    index.push_str("];\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("runner.rs"), runner).unwrap();
    fs::write(out.join("index.rs"), index).unwrap();
}
