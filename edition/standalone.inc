    ];
    let mut 条号 = None;
    let mut 另一面 = false;
    let mut 原文 = false;
    for 参数 in std::env::args().skip(1) {
        match 参数.as_str() {
            "--alt" => 另一面 = true,
            "--text" => 原文 = true,
            "-h" | "--help" => {
                println!("用法　book [条号] [--alt | --text]\n省略条号通读。--alt 读另一面，--text 只读法条。 ");
                return;
            }
            _ => match 参数.parse::<usize>() {
                Ok(n) if 条号.is_none() && (1..=全书.len()).contains(&n) => 条号 = Some(n),
                _ => { eprintln!("请输入 1 至 107 的条号。"); std::process::exit(2); }
            },
        }
    }
    if 原文 && 另一面 {
        eprintln!("原文只有一份，请单独使用 --text。");
        std::process::exit(2);
    }
    for (i, &(篇名, 法条, 读, 有分支)) in 全书.iter().enumerate() {
        if 条号.is_some_and(|n| n != i + 1) { continue; }
        if 条号.is_some() && 另一面 && !有分支 {
            eprintln!("这一条只有一种读法。");
            std::process::exit(2);
        }
        if 原文 { println!("{法条}\n"); }
        else { println!("{篇名}\n\n{}\n", 读(另一面)); }
    }
}
