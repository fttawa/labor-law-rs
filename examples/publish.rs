//! 用同一批函数生成单文件 Rust 和离线对照读本。
use labor_law_rs::{Article, BOOK, TRAILS, notes};
use std::{env, fmt::Write, fs, io, path::PathBuf, process::Command};

// JSON 嵌入 script 标签，额外转义 < 以阻止正文中的结束标签截断数据。
fn quote(text: &str) -> String {
    let mut json = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            '<' | '\0'..='\u{1f}' => write!(json, "\\u{:04x}", ch as u32).unwrap(),
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

fn array(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

fn base64(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut content = String::with_capacity(data.len().div_ceil(3) * 4);
    for group in data.chunks(3) {
        let mut value = 0u32;
        for i in 0..3 {
            value = value * 256 + u32::from(group.get(i).copied().unwrap_or_default());
        }
        for i in 0..4 {
            if i > group.len() {
                content.push('=');
            } else {
                content.push(CHARS[((value >> (18 - 6 * i)) & 63) as usize] as char);
            }
        }
    }
    content
}

fn record(a: &Article) -> String {
    let (margin, sources) = notes::margin(a.number);
    let links = array(
        sources
            .iter()
            .map(|(name, url)| array([quote(name), quote(url)])),
    );
    let choices = if let Some((base, alt)) = a.choices {
        array([quote(base), quote(alt)])
    } else {
        "[]".into()
    };
    let mut readings = vec![quote(&a.read(false))];
    if a.choices.is_some() {
        readings.push(quote(&a.read(true)));
    }
    let proof = labor_law_rs::proofs::PROOFS
        .iter()
        .find(|p| p.number == a.number)
        .map_or_else(
            || "null".to_string(),
            |p| {
                array(
                    [p.question, p.original, p.change, p.error, p.reason]
                        .into_iter()
                        .map(quote),
                )
            },
        );
    let output = array(readings);
    let text = [
        ("name", a.name),
        ("label", a.label),
        ("ordinal", a.ordinal),
        ("heading", a.heading),
        ("note", a.note),
        ("text", a.text),
        ("code", a.source),
        ("margin", margin),
    ]
    .into_iter()
    .map(|(key, value)| format!("\"{key}\":{}", quote(value)))
    .collect::<Vec<_>>()
    .join(",");
    format!(
        r#"{{"number":{},"chapter":{},"line":{},{text},"choices":{choices},"output":{output},"links":{links},"proof":{proof}}}"#,
        a.number, a.chapter, a.line
    )
}

fn contents() -> String {
    let mut out = String::from(
        "# 河西印刷厂 · 一百零七篇\n\n点篇名读 Rust，点条号读原文。双读篇目列出两种选择。\n",
    );
    let law = include_str!("../data/劳动法.txt");
    for a in BOOK {
        let start = law
            .lines()
            .position(|line| line.starts_with(&format!("{}　", a.label)))
            .unwrap()
            + 1;
        if a.number == 1 || BOOK[a.number - 2].chapter != a.chapter {
            writeln!(
                out,
                "\n## {}　{}\n\n| 条号 | 篇名 | 两种读法 |\n| --- | --- | --- |",
                a.ordinal, a.heading
            )
            .unwrap();
        }
        let choices = a
            .choices
            .map_or_else(String::new, |(one, two)| format!("{one} · {two}"));
        let end = a.line + a.source.lines().count() - 1;
        let last = start + a.text.lines().count() - 1;
        writeln!(out,"| [{}](../data/劳动法.txt#L{}-L{}) | [{}](../src/chapters/{}.rs#L{}-L{}) | {choices} |",a.number,start,last,a.name,a.heading,a.line,end).unwrap();
    }
    out
}

fn reader(wasm: &str) -> String {
    let pages = array(BOOK.iter().map(record));
    let trails = array(
        TRAILS
            .iter()
            .map(|(name, ids)| format!("[{}, {ids:?}]", quote(name))),
    );
    include_str!("../edition/reader.html")
        .replace("/*STYLE*/", include_str!("../edition/reader.css"))
        .replace("<!--ART-->", include_str!("../edition/factory.svg"))
        .replace("/*SCRIPT*/", include_str!("../edition/reader.js"))
        .replace("__TRAILS__", &trails)
        .replace("__WASM__", wasm)
        .replace("__ARTICLES__", &pages)
}

fn single_file() -> String {
    let mut result = String::from(
        "//! 劳动法.rs · 河西印刷厂\n//! rustc --edition=2024 劳动法.rs -o book\n//! ./book 38 · ./book 38 --alt · ./book 38 --text · ./book\n//! 虚构短篇，仅供阅读。原文为《中华人民共和国劳动法》2018 年第二次修正文本。\n//! 本文件由 cargo run --example publish 生成。\n#![forbid(unsafe_code)]\n\n",
    );
    let mut index = String::from(
        "fn main() {\n    type 书页 = (&'static str, &'static str, fn(bool) -> String, bool);\n    let 全书: &[书页] = &[\n",
    );
    for a in BOOK {
        if a.number == 1 || BOOK[a.number - 2].chapter != a.chapter {
            writeln!(result, "// ── {}　{} ──\n", a.ordinal, a.heading).unwrap();
        }
        writeln!(result, "/// {}　{}\n/// {}", a.label, a.name, a.note).unwrap();
        let f = if let Some((first, other)) = a.choices {
            writeln!(result, "/// {first} | {other}").unwrap();
            a.name.to_owned()
        } else {
            format!("|_| {}()", a.name)
        };
        writeln!(result, "{}\n", a.source).unwrap();
        writeln!(
            index,
            "        (\"{}　{}\", {:?}, {}, {}),",
            a.label,
            a.name,
            format!("{}　{}", a.label, a.text),
            f,
            a.choices.is_some()
        )
        .unwrap();
    }
    result.push_str(&index);
    result.push_str(include_str!("../edition/standalone.inc"));
    result
}
fn main() -> io::Result<()> {
    let target =
        env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from);
    let staging = target.join("edition-temp");
    fs::create_dir_all(&staging)?;
    let temp = staging.canonicalize()?;
    let status = Command::new(env!("CARGO"))
        .env("TEMP", &temp)
        .env("TMP", &temp)
        .args([
            "rustc",
            "--offline",
            "--locked",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--crate-type",
            "cdylib",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other(
            "编译读本的 WebAssembly 失败，请看上面的 cargo 输出",
        ));
    }
    let wasm = fs::read(target.join("wasm32-unknown-unknown/release/labor_law_rs.wasm"))?;
    assert!(wasm.starts_with(b"\0asm"));
    fs::create_dir_all("dist")?;
    fs::create_dir_all("docs")?;
    fs::write("docs/目录.md", contents())?;
    fs::write("dist/劳动法.rs", single_file())?;
    fs::write("dist/劳动法.html", reader(&base64(&wasm)))?;
    println!(
        "河西印刷厂 · 已付印 {} 条，{} 处选择。",
        BOOK.len(),
        BOOK.iter().filter(|a| a.choices.is_some()).count()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedding() {
        assert_eq!(quote("\n\"</script>\\"), r#""\n\"\u003c/script>\\""#);
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
    }
    #[test]
    fn edition_is_current() {
        assert_eq!(fs::read_to_string("docs/目录.md").unwrap(), contents());
        let rs = fs::read_to_string("dist/劳动法.rs").unwrap();
        assert!(
            rs == single_file(),
            "请重新执行 cargo run --example publish"
        );
        let html = fs::read_to_string("dist/劳动法.html").unwrap();
        let wasm = html
            .split_once("id=\"wasm\">")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        assert!(wasm.starts_with("AGFzbQ"));
        assert!(html == reader(wasm), "请重新生成读本");
    }
}
