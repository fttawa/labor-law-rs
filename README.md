# 劳动法.rs

河西印刷厂接到一批新活，印一本写着自己的书。

把《中华人民共和国劳动法》写成 **13 章、107 个可以单独编译的中文 Rust 函数**。其中 61 篇可以换一个选择，另有 6 张故意改错的校样，交给编译器挑错。

[下载全书 ZIP](https://github.com/fttawa/labor-law-rs/archive/refs/heads/main.zip) · [单文件 Rust](dist/劳动法.rs) · [离线对照读本](dist/劳动法.html) · [107 篇目录](docs/目录.md) · [法条原文](data/劳动法.txt)

## 把星期天还给我

[第三十八条](data/劳动法.txt#L121)说，用人单位应当保证劳动者每周至少休息一日。排班员把这一周借过去，老周等他用完。

```rust
pub fn 星期天(排满: bool) -> String {
    let 日历 = "星期一 星期二 星期三 星期四 星期五 星期六 星期天";
    let mut 一周 = 日历.split_whitespace();
    let 排班 = if 排满 { 7 } else { 6 };
    let 厂里 = 一周.by_ref().take(排班).count();
    let 我的 = 一周.next().unwrap_or("下星期再说");
    format!("这个星期，厂里要了{厂里}天。\n「爸，哪天教我骑车？」\n「{我的}。」")
}
```

运行 `cargo run --quiet --offline -- compare 38`，小满会问两遍同一个问题。

```text
〔排六天〕
这个星期，厂里要了6天。
「爸，哪天教我骑车？」
「星期天。」

〔把第七天也排上〕
这个星期，厂里要了7天。
「爸，哪天教我骑车？」
「下星期再说。」
```

`by_ref()` 把迭代器借给了厂里。借用结束，迭代器回来了。走过去的那几天没有回来。

读到[第四十四条](src/chapters/工作时间和休息休假.rs#L122-L140)，试试「休息日已补休」。小满还在等那辆车。

## 打开读本

解压 ZIP，用浏览器打开 [dist/劳动法.html](dist/劳动法.html)。也可以在 GitHub 的文件页点 **Download raw file**，只保存这一份 HTML。无需安装 Rust、联网或启动服务器。

![第三十八条《星期天》的函数、两种排班和法条原文](edition/reader.png)

- 按 `/` 搜 `小满`、`第四十四条`、`text:补休` 或 `rust:take`。按回车打开第一条结果。
- 用 `←` `→` 翻页，按 `B` 留书签。选「双读」找出有两种读法的篇目。手机上点左上角打开目录。
- 「阅读线索」把同一件事串起来。从「阿禾的工牌」看他长大，或跟着「小林的渡船」去找工资条上漏掉的两个小时。「连读」可读整章或整条线索。
- 点「运行」调用内嵌的 Rust WebAssembly。浏览器禁用 WebAssembly 时仍能读到生成时算出的结果。复制或下载本条源码，会带上 `main()` 和当前选中的实参。

## 编译器退回的六张校样

[第二十一条《再试一次》](src/chapters/劳动合同和集体合同.rs#L81-L86)里，人事科只有一枚试用章。

```rust
let 试用签 = String::from("试用一个月");
let 盖章 = move || 试用签;
let 第一份 = 盖章();
```

再添一句 `let 续签 = 盖章();`，`rustc` 报 `E0382`。这枚章是 `FnOnce`，盖下去就把那张签交出去了。

| 去哪一页 | 试着改一行 | 编译器的回信 |
| --- | --- | --- |
| [21 · 再试一次](src/chapters/劳动合同和集体合同.rs#L81-L86) | 续签时再盖一次试用章 | `E0382` 值已移走 |
| [22 · 封样](src/chapters/劳动合同和集体合同.rs#L90-L107) | 收发员照抄封套里的新商标 | `E0616` 私有字段 |
| [50 · 此人已领](src/chapters/工资.rs#L72-L82) | 同一个工资袋发两次 | `E0382` 值已移走 |
| [55 · 两把钥匙](src/chapters/劳动安全卫生.rs#L52-L62) | 拿两张培训记录顶替作业资格 | `E0308` 类型不符 |
| [68 · 学徒出师](src/chapters/职业培训.rs#L34-L53) | 让阿禾跳过岗前培训去开机 | `E0599` 找不到方法 |
| [74 · 只借你看](src/chapters/社会保险和福利.rs#L67-L80) | 监督的人动手改账 | `E0594` 不能通过共享借用赋值 |

读本里展开相应问题，看改动和原因。错误码由[测试](tests/proofs.rs)在本机调用 `rustc` 核实。正常的 `code 21` 可以独立编译，`proof 21` 则专门导出改错的那张。

## 带走一个 Rust 文件

[dist/劳动法.rs](dist/劳动法.rs) 含全部函数和 107 条原文。省略条号通读全书。以下是 PowerShell 示例。

```powershell
rustc --edition=2024 dist/劳动法.rs -o book.exe
.\book.exe 1
.\book.exe 38 --alt
.\book.exe 38 --text
.\book.exe 107
```

## 在仓库里读

只依赖 Rust 标准库，使用 Rust 1.93.1、edition 2024 验证。`list` 后面是章号，`run`、`pair`、`code` 后面是条号，也接受中文条号和篇名。

```sh
cargo run --quiet --offline -- list 4
cargo run --quiet --offline -- pair 第三十八条
cargo run --quiet --offline -- run 星期天 --alt
cargo run --quiet --offline -- compare 44
cargo run --quiet --offline -- find rust:take
cargo run --quiet --offline -- find text:休息
cargo run --quiet --offline -- trail 小满的自行车
cargo run --quiet --offline -- code 38 --alt
cargo run --quiet --offline -- proof
cargo run --quiet --offline -- all
```

也可以直接借用其中一篇。

```rust
use labor_law_rs::{article, chapters::工作时间和休息休假::星期天};

fn main() {
    let 这一页 = article(38).unwrap();
    assert_eq!(这一页.read(false), 星期天(false));
    println!("{}", 这一页.text);
}
```

## 重新付印

手写函数放在 [src/chapters](src/chapters)。每篇前两行是条号、篇名和代码旁注，可选第三行写两种读法。`build.rs` 校对章号和条号，生成目录与调用关系。以下第一条命令只在缺少 WebAssembly 编译目标时需要联网。

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example publish
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline --all-targets
cargo test --locked --offline --doc
cargo test --locked --offline --test standalone -- --ignored --nocapture
node tools/check-reader.mjs
```

`publish` 只在本地生成两份读本和篇目索引。独立编译测试会把 168 种读法逐份交给 `rustc`，与单文件和库的输出对照。最后一条命令用 Node.js 校验读本里实际嵌入的 WebAssembly，无需安装 npm 包。

## 关于原文

采用《中华人民共和国劳动法》2018 年 12 月 29 日第二次修正文本。工厂、人物、对话与数字算例均为虚构，故事可以发生在不同年份。一次选择只影响眼前这一页。篇名、代码旁注与辅助说明均为编者所加，未穷尽适用条件，不构成个案法律意见。原文和后续规定分开列出，详见[底本说明](data/README.md)。
