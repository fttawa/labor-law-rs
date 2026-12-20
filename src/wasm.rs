//! 导出一个无依赖的单线程 WebAssembly 入口。下一次调用之前，调用方需复制 UTF-8 文本。
use std::cell::RefCell;
thread_local! {static OUTPUT: RefCell<String> = const {RefCell::new(String::new())};}

// SAFETY: 这是本模块唯一导出的 read_page 符号。传入两个整数，无外部指针。
#[unsafe(no_mangle)]
pub extern "C" fn read_page(number: u32, alternate: u32) -> u64 {
    if !(1..=107).contains(&number) || alternate > 1 {
        return 0;
    }
    OUTPUT.with(|cell| {
        let mut text = cell.borrow_mut();
        *text = crate::run(number as usize, alternate == 1);
        ((text.len() as u64) << 32) | text.as_ptr() as u64
    })
}
