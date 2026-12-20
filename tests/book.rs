use labor_law_rs::{BOOK, TRAILS, article, chapters::*, find, lookup, notes};
use std::{collections::BTreeSet, fs};

#[test]
fn table_of_contents_matches_files() {
    assert_eq!(BOOK.len(), 107);
    let mut names = BTreeSet::new();
    let starts: Vec<_> = BOOK
        .chunk_by(|a, b| a.chapter == b.chapter)
        .map(|ch| ch[0].number)
        .collect();
    assert_eq!(starts, [1, 10, 16, 36, 46, 52, 58, 66, 70, 77, 85, 89, 106]);
    for (i, a) in BOOK.iter().enumerate() {
        assert_eq!(a.number, i + 1);
        assert!(names.insert(a.name));
        assert!(!a.text.is_empty() && !a.note.is_empty());
        assert_eq!(lookup(a.name).unwrap().number, i + 1);
        assert_eq!(lookup(a.label).unwrap().number, i + 1);
        assert!(a.source.starts_with(&format!("pub fn {}(", a.name)));
        assert_eq!(a.source.matches("\npub fn ").count(), 0);
        let chapter = fs::read_to_string(format!("src/chapters/{}.rs", a.heading))
            .unwrap()
            .replace("\r\n", "\n");
        assert!(
            chapter
                .lines()
                .skip(a.line - 1)
                .collect::<Vec<_>>()
                .join("\n")
                .starts_with(a.source)
        );
        let (note, links) = notes::margin(a.number);
        assert!(links.is_empty() || !note.is_empty());
        assert!(links.iter().all(|(_, url)| url.starts_with("https://")));
    }
}

#[test]
fn second_amendment_is_preserved() {
    for (n, phrase) in [
        (20, "同意续延"),
        (29, "孕期、产期、哺乳期"),
        (36, "四十四小时"),
        (61, "孕期禁忌从事的劳动"),
        (62, "九十天"),
        (69, "经备案的考核鉴定机构"),
        (82, "六十日"),
        (94, "市场监督管理部门"),
        (107, "1995年1月1日"),
    ] {
        assert!(article(n).unwrap().text.contains(phrase));
    }
    let mut law = String::new();
    for ch in BOOK.chunk_by(|a, b| a.chapter == b.chapter) {
        law.push_str(&format!("# {}　{}\n\n", ch[0].ordinal, ch[0].heading));
        for a in ch {
            law.push_str(&format!("{}　{}\n\n", a.label, a.text));
        }
    }
    assert_eq!(
        law.trim(),
        include_str!("../data/劳动法.txt")
            .trim()
            .replace("\r\n", "\n")
    );
}

#[test]
fn every_reading_uses_the_actual_function() {
    let mut forks = 0;
    for page in BOOK {
        let base = page.read(false);
        let other = page.read(true);
        assert!(!base.is_empty() && !other.is_empty());
        assert_eq!(page.read(false), base);
        assert_eq!(base != other, page.choices.is_some(), "{}", page.name);
        if let Some((label, alt)) = page.choices {
            forks += 1;
            assert!(!label.is_empty() && !alt.is_empty() && label != alt);
            assert_eq!(page.call(false), format!("{}(false)", page.name));
            assert!(
                page.program(true)
                    .ends_with(&format!("{}(true));\n}}\n", page.name))
            );
        } else {
            assert_eq!(page.call(false), format!("{}()", page.name));
        }
        assert!(page.program(false).starts_with(page.source));
    }
    assert_eq!(forks, 61);
}

#[test]
fn search_is_scoped() {
    for q in ["38", "038", "第三十八条", "星期天", "第38条", "三十八"] {
        assert_eq!(lookup(q).unwrap().number, 38);
    }
    for q in ["0", "108", "-3", "三十八章", "", "十万"] {
        assert!(lookup(q).is_none());
    }
    assert!(article(0).is_none() && article(108).is_none());
    assert_eq!(find("rust:by_ref")[0].number, 38);
    assert!(find("text:下星期再说").is_empty());
    assert_eq!(find("下星期再说")[0].number, 38);
    assert_eq!(find("text:补休")[0].number, 44);
    assert_eq!(find("第三十八条").len(), 1);
    assert_eq!(find("小满 车票").len(), 0);
    assert!(!find("小满").is_empty());
    assert!(find(" ").is_empty() && find("rust:").is_empty());
}

#[test]
fn named_routes_have_valid_destinations() {
    let mut titles = BTreeSet::new();
    for &(title, route) in TRAILS {
        assert!(titles.insert(title));
        assert!(route.len() > 1);
        let mut stops = BTreeSet::new();
        for &id in route {
            assert!(article(id).is_some() && stops.insert(id));
        }
    }
    assert_eq!(TRAILS.len(), 8);
}

#[test]
fn last_page_answers_first_page() {
    assert!(总则::三个空格().contains("保护劳动者的合法权益"));
    assert!(附则::零点付印(false).ends_with("他在上面。"));
    assert!(附则::零点付印(true).contains("明天施行"));
}

#[test]
fn the_extra_day_changes_the_last_line() {
    use 工作时间和休息休假::*;
    assert!(星期天(false).ends_with("「星期天。」"));
    assert!(星期天(true).ends_with("「下星期再说。」"));
    assert!(两只钟(true).contains("钟响了"));
    assert!(!两只钟(false).contains("钟响了"));
    assert!(第三十七个小时(true).contains("写在桌上"));
    assert!(七顿晚饭().contains("共5天"));
    let base = 同样的两小时(false);
    let rest = 同样的两小时(true);
    for price in ["90元", "120元", "180元"] {
        assert!(base.contains(price));
    }
    assert!(rest.contains("补回两小时") && rest.contains("180元") && !rest.contains("120元"));
}

#[test]
fn arithmetic_supports_the_story() {
    assert!(劳动合同和集体合同::信封厚了半个月(false).contains("15000元"));
    assert!(劳动合同和集体合同::信封厚了半个月(true).contains("18000元"));
    assert!(工资::底线(true).contains("200元"));
    assert!(女职工和未成年工特殊保护::把日历接长(false).contains("98天"));
    assert!(女职工和未成年工特殊保护::把日历接长(true).contains("113天"));
    assert!(劳动争议::两只秒表(false).contains("一般一年"));
    assert!(劳动争议::两只秒表(true).contains("四十五日"));
    assert!(法律责任::少印的那一行(false).contains("120元"));
    assert!(法律责任::少印的那一行(true).contains("相差0元"));
}

#[test]
fn a_stop_button_really_stops_iteration() {
    assert!(!劳动安全卫生::红钮(false).contains("落刀"));
    assert!(劳动安全卫生::红钮(true).contains("落刀"));
    assert!(劳动合同和集体合同::最后一册().contains("明年一月"));
    assert!(劳动合同和集体合同::通知().contains("三十日后离职"));
    assert!(法律责任::找回五月(true).contains("五月回到"));
}
