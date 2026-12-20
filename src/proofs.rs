//! 六处校样故意只改一行。tests/proofs.rs 把改过的完整程序交给 rustc 核对错误码。
use crate::article;

#[derive(Debug)]
pub struct Proof {
    pub number: usize,
    pub question: &'static str,
    pub original: &'static str,
    pub change: &'static str,
    pub error: &'static str,
    pub reason: &'static str,
}
impl Proof {
    pub fn program(&self) -> String {
        let source = article(self.number).unwrap().program(false);
        assert_eq!(
            source.matches(self.original).count(),
            1,
            "请核对第 {} 条的校样",
            self.number
        );
        source.replacen(self.original, self.change, 1)
    }
}

pub const PROOFS: &[Proof] = &[
    Proof {
        number: 21,
        question: "同一枚试用章，再盖一次呢？",
        original: "let 第一份 = 盖章();",
        change: "let (第一份, _续签) = (盖章(), 盖章());",
        error: "E0382",
        reason: "闭包把捕获的 String 交给了第一份合同。它只能调用一次，第二次再找它，值已经移走。",
    },
    Proof {
        number: 22,
        question: "收发员能照抄封套里的商标吗？",
        original: "新商标.回执()",
        change: "新商标.1",
        error: "E0616",
        reason: "制版室公开了回执方法，封套的第二个字段仍是私有的。模块外不能直接读取。",
    },
    Proof {
        number: 50,
        question: "能把同一个工资袋发两次吗？",
        original: "let 我的 = 发给本人(信封);",
        change: "let 我的 = 发给本人(信封) + 发给本人(信封);",
        error: "E0382",
        reason: "信封在第一次调用时已经交了出去。工资条有副本，工资袋没有实现 Copy。",
    },
    Proof {
        number: 55,
        question: "拿两张培训记录顶替作业资格呢？",
        original: "上岗(专门培训, 特种作业资格)",
        change: "上岗(专门培训, 专门培训)",
        error: "E0308",
        reason: "上岗的两个参数类型不同。第二个位置需要特种作业资格，培训记录再多也填不进去。",
    },
    Proof {
        number: 68,
        question: "跳过岗前培训，直接开机呢？",
        original: "let 阿禾 = 阿禾.岗前培训();",
        change: "// 跳过岗前培训",
        error: "E0599",
        reason: "少了这一句，阿禾仍然是学徒。开机方法只写在技工的实现里。",
    },
    Proof {
        number: 74,
        question: "监督的人能顺手改掉账吗？",
        original: "账.iter().sum()",
        change: "账[0] = 0; 账.iter().sum()",
        error: "E0594",
        reason: "监督收到的是共享切片 &[i32]。它可以逐笔核算，没有改写第一笔的权限。",
    },
];
