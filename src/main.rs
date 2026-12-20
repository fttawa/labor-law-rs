use labor_law_rs::{Article, BOOK, TRAILS, find, lookup, notes};
use std::{
    env,
    fmt::Write,
    io::{self, Write as _},
    process::ExitCode,
};

const HELP: &str = "劳动法.rs · 河西印刷厂

  cargo run --quiet -- 38              读《星期天》
  cargo run --quiet -- run 38 --alt    把第七天也排上
  cargo run --quiet -- compare 38      两种排法并排读
  cargo run --quiet -- pair 第三十八条  读改写、旁注和原文
  cargo run --quiet -- code 星期天     导出带 main() 的独立程序
  cargo run --quiet -- text 38         只读法条，省略条号读全文
  cargo run --quiet -- find 小满       搜人物、语句或函数名
  cargo run --quiet -- find rust:take  搜源码，用 text: 限定法条
  cargo run --quiet -- proof           六张故意改错的校样，加条号导出
  cargo run --quiet -- trail           列阅读线索，加编号通读一条线
  cargo run --quiet -- list 4          第四章目录，省略章号列全书
  cargo run --quiet -- all             从第一条读到第一百零七条

虚构的短篇与简化算例，仅供阅读。法条以正式公布文本为准。";

fn page(q: &str) -> Result<&'static Article, String> {
    lookup(q).ok_or_else(|| format!("找不到「{q}」。请输入 1 至 107 的条号或篇名。"))
}
fn chapter(q: Option<&String>) -> Result<Vec<&'static Article>, String> {
    let Some(q) = q else {
        return Ok(BOOK.iter().collect());
    };
    let pages: Vec<_> = BOOK
        .iter()
        .filter(|a| a.ordinal == q || a.heading == q || q.parse() == Ok(a.chapter))
        .collect();
    if pages.is_empty() {
        Err(format!("找不到「{q}」，全书共十三章。"))
    } else {
        Ok(pages)
    }
}
fn title(a: &Article) -> String {
    format!("{}　{}", a.label, a.name)
}
fn command(args: &[String]) -> Result<String, String> {
    let mut out = String::new();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "help" | "-h" | "--help" | "帮助" => writeln!(out, "{HELP}").unwrap(),
        "proof" | "校样" if args.len() <= 2 => {
            use labor_law_rs::proofs::PROOFS;
            if let Some(q) = args.get(1) {
                let id = page(q)?.number;
                let p = PROOFS
                    .iter()
                    .find(|p| p.number == id)
                    .ok_or_else(|| "这篇没有改错校样，请先用 proof 看目录。".to_string())?;
                return Ok(format!(
                    "// {}\n// 这张校样故意改错一行，预期 rustc 报 {}。\n{}",
                    p.question,
                    p.error,
                    p.program()
                ));
            }
            for p in PROOFS {
                writeln!(out, "{:03}　{}　{}", p.number, p.question, p.error).unwrap();
            }
        }
        "list" | "目录" | "all" | "全书" if args.len() <= 2 => {
            let list = matches!(cmd, "list" | "目录");
            let mut last = 0;
            for a in chapter(args.get(1))? {
                if a.chapter != last {
                    writeln!(out, "\n{}　{}\n", a.ordinal, a.heading).unwrap();
                    last = a.chapter;
                }
                if list {
                    writeln!(
                        out,
                        "{:03}　{}{}",
                        a.number,
                        a.name,
                        if a.choices.is_some() { "  ◇" } else { "" }
                    )
                    .unwrap();
                } else {
                    writeln!(out, "{}\n{}\n", title(a), a.read(false)).unwrap();
                }
            }
        }
        "text" | "原文" if args.len() <= 2 => {
            if let Some(q) = args.get(1) {
                let a = page(q)?;
                writeln!(out, "{}　{}", a.label, a.text).unwrap();
            } else {
                out.push_str(include_str!("../data/劳动法.txt"));
            }
        }
        "find" | "搜索" => {
            let q = args[1..].join(" ");
            if q.trim().is_empty() {
                return Err("请输入要查找的词。".into());
            }
            for a in find(&q) {
                let preview = if let Some(key) = q.strip_prefix("rust:") {
                    a.source
                        .lines()
                        .find(|s| s.contains(key))
                        .unwrap_or(a.name)
                        .trim()
                        .to_owned()
                } else if let Some(key) = q.strip_prefix("text:") {
                    a.text
                        .lines()
                        .find(|s| s.contains(key))
                        .unwrap_or(a.name)
                        .to_owned()
                } else {
                    let alt = a.read(true);
                    let base = a.read(false);
                    base.lines()
                        .chain(alt.lines())
                        .chain(a.text.lines())
                        .find(|s| s.contains(&q))
                        .unwrap_or(a.note)
                        .to_owned()
                };
                writeln!(out, "{:03}　{}　{}", a.number, a.name, preview).unwrap();
            }
            if out.is_empty() {
                return Err(format!("没找到「{q}」。"));
            }
        }
        "trail" | "线索" if args.len() <= 2 => {
            if let Some(q) = args.get(1) {
                let (name, ids) = TRAILS
                    .iter()
                    .enumerate()
                    .find(|(i, (name, _))| q.parse() == Ok(i + 1) || name == q)
                    .map(|(_, t)| t)
                    .ok_or_else(|| "请先用 trail 查看线索编号。".to_string())?;
                writeln!(out, "{name}\n").unwrap();
                for &id in *ids {
                    let a = &BOOK[id - 1];
                    writeln!(out, "{}\n{}\n", title(a), a.read(false)).unwrap();
                }
            } else {
                for (i, (name, seq)) in TRAILS.iter().enumerate() {
                    writeln!(out, "{}　{}　{seq:?}", i + 1, name).unwrap();
                }
            }
        }
        _ => {
            let (mode, rest) = match cmd {
                "pair" | "对照" => ("pair", &args[1..]),
                "run" | "读" => ("run", &args[1..]),
                "compare" | "两面" => ("compare", &args[1..]),
                "code" | "源码" => ("code", &args[1..]),
                _ => ("run", args),
            };
            let (q, alt) = match rest {
                [q] => (q, false),
                [q, option] if option == "--alt" && mode != "compare" => (q, true),
                _ => return Err("请指定一条，例如 compare 38。用 --help 查看用法。".into()),
            };
            let a = page(q)?;
            if (alt || mode == "compare") && a.choices.is_none() {
                return Err(format!(
                    "{}只有一种读法。用 list 查找带 ◇ 的条文。",
                    title(a)
                ));
            }
            if mode == "code" {
                return Ok(a.program(alt));
            }
            writeln!(out, "{}\n", title(a)).unwrap();
            if mode == "compare" {
                let (first, other) = a.choices.unwrap();
                writeln!(
                    out,
                    "〔{first}〕\n{}\n\n〔{other}〕\n{}",
                    a.read(false),
                    a.read(true)
                )
                .unwrap();
            } else {
                writeln!(out, "{}", a.read(alt)).unwrap();
                if mode == "pair" {
                    writeln!(
                        out,
                        "\n{}\n{}\n\n{}　{}",
                        a.call(alt),
                        a.note,
                        a.label,
                        a.text
                    )
                    .unwrap();
                    let (margin, links) = notes::margin(a.number);
                    if !margin.is_empty() {
                        writeln!(out, "\n{margin}").unwrap();
                    }
                    for (name, url) in links {
                        writeln!(out, "《{name}》  {url}").unwrap();
                    }
                }
            }
        }
    }
    Ok(out)
}
fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match command(&args) {
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Ok(text) => match io::stdout().lock().write_all(text.as_bytes()) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("写入失败，{e}");
                ExitCode::FAILURE
            }
        },
    }
}
