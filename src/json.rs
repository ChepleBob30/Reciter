//! JSON 模块入口，重新导出词库与词性映射表读取所需的内容。
//! JSON module entry that re-exports the word-list and term-map loading items.

mod term_map;
mod word_list;

#[allow(unused_imports)]
pub use term_map::{PartOfSpeechMap, TermMapLoadError, load_term_map};

// 释义类型和错误类型供后续模块使用，主程序目前还没有直接引用。
// The explanation and error types are kept for later modules; the binary does not use them yet.
#[allow(unused_imports)]
pub use word_list::{WordEntry, WordExplanation, WordLoadError, load_word_entries};
