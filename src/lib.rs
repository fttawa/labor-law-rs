//! 劳动法.rs · 河西印刷厂的一百零七个故事。
//!
//! ```
//! use labor_law_rs::{article, chapters::工作时间和休息休假::星期天};
//! let page = article(38).unwrap();
//! assert_eq!(page.read(false), 星期天(false));
//! assert!(page.read(true).ends_with("「下星期再说。」"));
//! ```
#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]
pub mod chapters;
include!(concat!(env!("OUT_DIR"), "/runner.rs"));

#[cfg(not(target_arch = "wasm32"))]
mod book;
#[cfg(not(target_arch = "wasm32"))]
pub use book::*;
#[cfg(not(target_arch = "wasm32"))]
pub mod notes;
#[cfg(not(target_arch = "wasm32"))]
pub mod proofs;
#[cfg(target_arch = "wasm32")]
mod wasm;
