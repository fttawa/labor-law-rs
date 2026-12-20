//! 只读的书目与跳转。条号及章号均从一开始。
#[derive(Clone, Copy, Debug)]
pub struct Article {
    pub number: usize,
    pub chapter: usize,
    pub ordinal: &'static str,
    pub heading: &'static str,
    pub label: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub choices: Option<(&'static str, &'static str)>,
    pub text: &'static str,
    pub source: &'static str,
    pub line: usize,
}
include!(concat!(env!("OUT_DIR"), "/index.rs"));

impl Article {
    pub fn read(&self, alternate: bool) -> String {
        crate::run(self.number, alternate)
    }
    pub fn call(&self, alternate: bool) -> String {
        match self.choices {
            Some(_) => format!("{}({alternate})", self.name),
            None => format!("{}()", self.name),
        }
    }
    pub fn program(&self, alternate: bool) -> String {
        format!(
            "{}\n\nfn main() {{\n    println!(\"{{}}\", {});\n}}\n",
            self.source,
            self.call(alternate)
        )
    }
    pub fn matches(&self, query: &str) -> bool {
        !query.trim().is_empty()
            && query.split_whitespace().all(|q| {
                if let Some(needle) = q.strip_prefix("rust:") {
                    return !needle.is_empty() && self.source.contains(needle);
                }
                if let Some(needle) = q.strip_prefix("text:") {
                    return !needle.is_empty() && self.text.contains(needle);
                }
                let parts = [self.name, self.label, self.heading, self.note, self.text];
                parts.iter().any(|p| p.contains(q))
                    || self.read(false).contains(q)
                    || (self.choices.is_some() && self.read(true).contains(q))
            })
    }
}

pub fn article(number: usize) -> Option<&'static Article> {
    BOOK.get(number.checked_sub(1)?)
}

pub fn lookup(query: &str) -> Option<&'static Article> {
    let q = query.trim();
    let n = q.strip_prefix('第').unwrap_or(q);
    let n = n.strip_suffix('条').unwrap_or(n);
    if let Ok(id) = n.parse() {
        return article(id);
    }
    let label = format!("第{n}条");
    BOOK.iter().find(|p| p.label == label || p.name == q)
}

pub fn find(query: &str) -> Vec<&'static Article> {
    if let Some(p) = lookup(query).filter(|p| p.name != query) {
        return vec![p];
    }
    BOOK.iter().filter(|p| p.matches(query)).collect()
}

/// 工友们的阅读路线。每次选择只影响手里这一页。
pub const TRAILS: &[(&str, &[usize])] = &[
    ("一张校样", &[1, 4, 18, 35, 89, 90, 105, 106, 107]),
    ("小满的自行车", &[38, 40, 41, 42, 43, 44, 50, 56]),
    ("阿禾的工牌", &[15, 58, 64, 65, 67, 68, 69, 95]),
    ("阿青的红铅笔", &[12, 13, 17, 19, 22, 60, 61, 62, 63, 102]),
    (
        "小林的渡船",
        &[10, 11, 14, 16, 24, 27, 45, 51, 91, 77, 79, 80],
    ),
    (
        "老梁的卷宗",
        &[7, 8, 25, 26, 30, 33, 34, 82, 83, 88, 101, 103],
    ),
    ("陈师傅的钥匙", &[6, 52, 53, 54, 55, 56, 57, 92, 93]),
    ("账本和橡皮", &[70, 72, 100, 73, 74, 104, 76]),
];
