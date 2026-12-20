use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::Deserialize;

/// 选择题词条的 `type` 字段使用的固定文字。
/// The fixed `type` value used by word-selection entries.
pub const WORD_SELECTION_TYPE: &str = "word_selection";

/// 词性到释义列表的映射，保留 JSON 文件中的词性顺序。
/// A map from part of speech to explanations, keeping the JSON order.
pub type WordExplanation = IndexMap<String, Vec<String>>;

/// 一条词库中的词条。
/// One entry read from the word bank.
#[derive(Debug, Clone, Deserialize)]
pub struct WordEntry {
    #[serde(rename = "type")]
    pub entry_type: String,
    pub word: String,
    pub word_explanation: WordExplanation,
}

/// 读取词库文件时可能出现的错误。
/// Errors that may occur while reading the word bank file.
#[derive(Debug)]
pub enum WordLoadError {
    /// 词库文件无法读取，保存路径和原始错误。
    /// The word bank file could not be read; path and source are kept.
    ReadFileFailed {
        path: PathBuf,
        source: std::io::Error,
    },
    /// 词库 JSON 无法解析，保存路径和原始错误。
    /// The word bank JSON could not be parsed; path and source are kept.
    ParseJsonFailed {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl fmt::Display for WordLoadError {
    /// 输出带文件路径的中文错误说明。
    /// Print a Chinese error message that includes the file path.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFileFailed { path, source } => {
                write!(formatter, "无法读取词库文件 {}：{source}", path.display())
            }
            Self::ParseJsonFailed { path, source } => {
                write!(
                    formatter,
                    "无法解析词库文件 {} 的 JSON：{source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for WordLoadError {
    /// 返回引发当前错误的底层错误。
    /// Return the underlying error that caused this one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ReadFileFailed { source, .. } => Some(source),
            Self::ParseJsonFailed { source, .. } => Some(source),
        }
    }
}

/// 读取词库文件，只返回 `word_selection` 类型的词条。
/// Read the word bank file and return only entries of type `word_selection`.
pub fn load_word_entries(path: &Path) -> Result<Vec<WordEntry>, WordLoadError> {
    // 读取词库文本，读取失败时保留路径和原始错误。
    // Read the word bank text and keep the path and source on failure.
    let text = fs::read_to_string(path).map_err(|source| WordLoadError::ReadFileFailed {
        path: path.to_path_buf(),
        source,
    })?;

    // 解析 JSON 数组，解析失败时保留路径和原始错误。
    // Parse the JSON array and keep the path and source on failure.
    let mut word_entries: Vec<WordEntry> =
        serde_json::from_str(&text).map_err(|source| WordLoadError::ParseJsonFailed {
            path: path.to_path_buf(),
            source,
        })?;

    // 只保留选择题词条，其他用途的词条会被丢弃。
    // Keep only word-selection entries and discard all other purposes.
    word_entries.retain(|entry| entry.entry_type == WORD_SELECTION_TYPE);

    Ok(word_entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 把测试用的 JSON 写入临时文件，并返回它的路径。
    /// Write test JSON into a temporary file and return its path.
    fn write_temp_word_file(name: &str, content: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("reciter_test_{}_{}.json", std::process::id(), name));
        fs::write(&path, content).expect("临时词库文件应当可以写入");
        path
    }

    /// 验证读取函数保留选择题词条的顺序和词性顺序。
    /// Check that loading keeps the selection entry order and part-of-speech order.
    #[test]
    fn load_keeps_selection_order() {
        let content = r#"[
            {"type":"word_selection","word":"alpha","word_explanation":{"verb":["动作"],"noun":["名词"]}},
            {"type":"other","word":"beta","word_explanation":{"noun":["其他"]}},
            {"type":"word_selection","word":"gamma","word_explanation":{"adjective":["形容词"]}}
        ]"#;
        let path = write_temp_word_file("selection_order", content);
        let entries = load_word_entries(&path).expect("合法词库应当可以读取");

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].word, "alpha");
        assert_eq!(entries[1].word, "gamma");
        let parts_of_speech: Vec<&str> = entries[0]
            .word_explanation
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(parts_of_speech, ["verb", "noun"]);

        fs::remove_file(path).expect("临时词库文件应当可以删除");
    }

    /// 验证无效 JSON、非数组和缺字段都按解析失败处理。
    /// Check that invalid JSON, a non-array root, and missing fields fail parsing.
    #[test]
    fn load_rejects_bad_json() {
        let cases = [
            ("broken_json", "{"),
            ("not_array", "{}"),
            (
                "missing_field",
                r#"[{"type":"word_selection","word":"alpha"}]"#,
            ),
        ];
        for (name, content) in cases {
            let path = write_temp_word_file(name, content);
            let result = load_word_entries(&path);
            assert!(matches!(result, Err(WordLoadError::ParseJsonFailed { .. })));
            fs::remove_file(path).expect("临时词库文件应当可以删除");
        }
    }

    /// 验证文件不存在时返回读取失败错误。
    /// Check that a missing file returns the read-failure error.
    #[test]
    fn load_reports_missing_file() {
        let path =
            std::env::temp_dir().join(format!("reciter_test_missing_{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        let result = load_word_entries(&path);
        assert!(matches!(result, Err(WordLoadError::ReadFileFailed { .. })));
    }

    /// 验证空数组和只有其他类型词条的数组都返回空列表。
    /// Check that an empty array and an array of other types both return an empty list.
    #[test]
    fn load_empty_without_selection() {
        let cases = [
            ("empty_array", "[]"),
            (
                "other_only",
                r#"[{"type":"other","word":"beta","word_explanation":{}}]"#,
            ),
        ];
        for (name, content) in cases {
            let path = write_temp_word_file(name, content);
            let entries = load_word_entries(&path).expect("合法 JSON 应当可以读取");
            assert!(entries.is_empty());
            fs::remove_file(path).expect("临时词库文件应当可以删除");
        }
    }
}
