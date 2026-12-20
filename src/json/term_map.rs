use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;

/// 词性完整名称到词性缩写的映射表。
/// Map from full part-of-speech names to abbreviations.
pub type PartOfSpeechMap = IndexMap<String, String>;

/// 读取词性映射表时可能出现的错误。
/// Errors that may occur while reading the part-of-speech map.
#[derive(Debug)]
pub enum TermMapLoadError {
    /// 映射表文件无法读取，保存路径和原始错误。
    /// The map file could not be read; path and source are kept.
    ReadFileFailed {
        path: PathBuf,
        source: std::io::Error,
    },
    /// 映射表 JSON 无法解析，保存路径和原始错误。
    /// The map JSON could not be parsed; path and source are kept.
    ParseJsonFailed {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl fmt::Display for TermMapLoadError {
    /// 输出带文件路径的中文错误说明。
    /// Print a Chinese error message that includes the file path.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFileFailed { path, source } => {
                write!(
                    formatter,
                    "无法读取词性映射文件 {}：{source}",
                    path.display()
                )
            }
            Self::ParseJsonFailed { path, source } => {
                write!(
                    formatter,
                    "无法解析词性映射文件 {} 的 JSON：{source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for TermMapLoadError {
    /// 返回引发当前错误的底层错误。
    /// Return the underlying error that caused this one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ReadFileFailed { source, .. } => Some(source),
            Self::ParseJsonFailed { source, .. } => Some(source),
        }
    }
}

/// 读取词性映射表文件，返回完整名称到缩写的映射。
/// Read the part-of-speech map file and return full names mapped to abbreviations.
pub fn load_term_map(path: &Path) -> Result<PartOfSpeechMap, TermMapLoadError> {
    // 读取映射表文本，读取失败时保留路径和原始错误。
    // Read the map text and keep the path and source on failure.
    let text = fs::read_to_string(path).map_err(|source| TermMapLoadError::ReadFileFailed {
        path: path.to_path_buf(),
        source,
    })?;

    // 解析 JSON 对象，解析失败时保留路径和原始错误。
    // Parse the JSON object and keep the path and source on failure.
    let term_map =
        serde_json::from_str(&text).map_err(|source| TermMapLoadError::ParseJsonFailed {
            path: path.to_path_buf(),
            source,
        })?;

    Ok(term_map)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 把测试用的 JSON 写入临时文件，并返回它的路径。
    /// Write test JSON into a temporary file and return its path.
    fn write_temp_term_map(name: &str, content: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "reciter_term_map_test_{}_{}.json",
            std::process::id(),
            name
        ));
        fs::write(&path, content).expect("临时映射表文件应当可以写入");
        path
    }

    /// 验证读取函数保留完整词性名称和缩写的对应关系。
    /// Check that loading keeps the mapping from full names to abbreviations.
    #[test]
    fn load_reads_valid_map() {
        let content = r#"{"noun":"n.","adjective":"adj.","transitive verb":"vt."}"#;
        let path = write_temp_term_map("valid_map", content);
        let term_map = load_term_map(&path).expect("合法映射表应当可以读取");

        assert_eq!(term_map.len(), 3);
        assert_eq!(term_map.get("noun").map(String::as_str), Some("n."));
        assert_eq!(term_map.get("adjective").map(String::as_str), Some("adj."));
        assert_eq!(
            term_map.get("transitive verb").map(String::as_str),
            Some("vt.")
        );
        let full_names: Vec<&str> = term_map.keys().map(String::as_str).collect();
        assert_eq!(full_names, ["noun", "adjective", "transitive verb"]);

        fs::remove_file(path).expect("临时映射表文件应当可以删除");
    }

    /// 验证无效 JSON、顶层数组和值不是字符串都按解析失败处理。
    /// Check that invalid JSON, a top-level array, and non-string values fail parsing.
    #[test]
    fn load_rejects_bad_map() {
        let cases = [
            ("broken_json", "{"),
            ("top_level_array", r#"["noun","n."]"#),
            ("number_value", r#"{"noun":1}"#),
        ];
        for (name, content) in cases {
            let path = write_temp_term_map(name, content);
            let result = load_term_map(&path);
            assert!(matches!(
                result,
                Err(TermMapLoadError::ParseJsonFailed { .. })
            ));
            fs::remove_file(path).expect("临时映射表文件应当可以删除");
        }
    }

    /// 验证文件不存在时返回读取失败错误。
    /// Check that a missing file returns the read-failure error.
    #[test]
    fn load_reports_missing_map_file() {
        let path = std::env::temp_dir().join(format!(
            "reciter_term_map_test_missing_{}.json",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let result = load_term_map(&path);
        assert!(matches!(
            result,
            Err(TermMapLoadError::ReadFileFailed { .. })
        ));
    }

    /// 验证空对象返回空映射表。
    /// Check that an empty object returns an empty map without an error.
    #[test]
    fn load_accepts_empty_map() {
        let path = write_temp_term_map("empty_map", "{}");
        let term_map = load_term_map(&path).expect("空对象应当可以读取");

        assert!(term_map.is_empty());
        fs::remove_file(path).expect("临时映射表文件应当可以删除");
    }
}
