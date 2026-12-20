use std::path::Path;

use eframe::egui;
use rand::seq::SliceRandom;

use crate::json::{WordEntry, load_word_entries};

/// 词库文件相对于项目根目录的路径。
/// Path of the word bank file relative to the project root.
const WORD_LIST_PATH: &str = "config/subjects/english/words.json";

/// 词语显示窗口需要保存的全部状态。
/// All state kept by the word display window.
pub struct ReciterApplication {
    /// 已经随机排序的 `word_selection` 词条。
    /// The `word_selection` entries after the one-time shuffle.
    word_entries: Vec<WordEntry>,
    /// 当前词条在 `word_entries` 中的位置。
    /// Position of the current entry inside `word_entries`.
    current_position: usize,
    /// 词库读取失败时显示给用户的文字。
    /// Message shown to the user when loading the word bank fails.
    load_error: Option<String>,
}

impl ReciterApplication {
    /// 创建应用：加载字体，读取词库，并随机打乱词条。
    /// Create the app: load the font, read the word bank, and shuffle entries.
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        Self::configure_chinese_font(&creation_context.egui_ctx);

        // 读取词库，成功时打乱顺序，失败时保存错误文字。
        // Load the word bank, shuffle on success, and save the error on failure.
        match load_word_entries(Path::new(WORD_LIST_PATH)) {
            Ok(mut word_entries) => {
                Self::shuffle_word_entries(&mut word_entries);
                Self {
                    word_entries,
                    current_position: 0,
                    load_error: None,
                }
            }
            Err(error) => Self {
                word_entries: Vec::new(),
                current_position: 0,
                load_error: Some(error.to_string()),
            },
        }
    }

    /// 使用系统随机数就地把词条顺序打乱一次。
    /// Shuffle the entries in place once using the system random source.
    fn shuffle_word_entries(word_entries: &mut [WordEntry]) {
        let mut generator = rand::rng();
        word_entries.shuffle(&mut generator);
    }

    /// 把随程序打包的中文字体注册为后备字体。
    /// Register the bundled Chinese font as a fallback font.
    fn configure_chinese_font(context: &egui::Context) {
        let font_data =
            egui::FontData::from_static(include_bytes!("../assets/fonts/NotoSansSC-Variable.ttf"));

        // 英文字符继续使用默认字体，缺少的中文字符回退到 Noto Sans SC。
        // Keep default fonts for Latin text and fall back to Noto Sans SC for Chinese.
        context.add_font(egui::FontInsert::new(
            "noto_sans_sc",
            font_data,
            vec![
                egui::InsertFontFamily {
                    family: egui::FontFamily::Proportional,
                    priority: egui::FontPriority::Lowest,
                },
                egui::InsertFontFamily {
                    family: egui::FontFamily::Monospace,
                    priority: egui::FontPriority::Lowest,
                },
            ],
        ));
    }

    /// 当前位置不在开头时，移动到上一个词条。
    /// Move to the previous entry unless already at the start.
    fn move_to_previous(&mut self) {
        if self.current_position > 0 {
            self.current_position -= 1;
        }
    }

    /// 当前位置不在末尾时，移动到下一个词条。
    /// Move to the next entry unless already at the end.
    fn move_to_next(&mut self) {
        if self.current_position.saturating_add(1) < self.word_entries.len() {
            self.current_position += 1;
        }
    }
}

impl eframe::App for ReciterApplication {
    /// 每一帧绘制底部切换按钮和中间的词条内容。
    /// Draw the bottom navigation buttons and the middle entry content each frame.
    fn ui(&mut self, interface: &mut egui::Ui, _application_frame: &mut eframe::Frame) {
        // 底部按钮区始终显示，并按当前位置决定两个按钮是否可用。
        // Always show the bottom buttons and enable each one according to position.
        egui::Panel::bottom("word_navigation_panel").show(interface, |interface| {
            interface.horizontal_centered(|interface| {
                let previous_enabled = self.current_position > 0;
                if interface
                    .add_enabled(previous_enabled, egui::Button::new("上一个"))
                    .clicked()
                {
                    self.move_to_previous();
                }

                let next_enabled =
                    self.current_position.saturating_add(1) < self.word_entries.len();
                if interface
                    .add_enabled(next_enabled, egui::Button::new("下一个"))
                    .clicked()
                {
                    self.move_to_next();
                }
            });
        });

        // 中间区域先显示错误或空词库提示，否则显示当前词条。
        // Show an error or the empty-bank notice first; otherwise show the current entry.
        egui::CentralPanel::default().show(interface, |interface| {
            if let Some(load_error) = &self.load_error {
                interface.centered_and_justified(|interface| {
                    interface.label(load_error.as_str());
                });
                return;
            }

            let Some(word_entry) = self.word_entries.get(self.current_position) else {
                interface.centered_and_justified(|interface| {
                    interface.label("词库为空");
                });
                return;
            };

            // 在上方居中显示单词，并在下方留出一段空白。
            // Center the word at the top and leave a gap beneath it.
            interface.vertical_centered(|interface| {
                interface.add_space(24.0);
                interface.label(
                    egui::RichText::new(word_entry.word.as_str())
                        .size(56.0)
                        .strong(),
                );
            });
            interface.add_space(16.0);

            // 把词性和释义放进可滚动区域，内容过多时可以上下滚动查看。
            // Put parts of speech and explanations in a scroll area for long content.
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(interface, |interface| {
                    interface.vertical_centered(|interface| {
                        for (part_of_speech, explanations) in &word_entry.word_explanation {
                            interface.label(
                                egui::RichText::new(part_of_speech.as_str())
                                    .size(22.0)
                                    .strong(),
                            );
                            for explanation in explanations {
                                interface.label(format!("· {explanation}"));
                            }
                            interface.add_space(16.0);
                        }
                    });
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// 用给定的单词创建词条，供导航和打乱测试使用。
    /// Build an entry for the given word for navigation and shuffle tests.
    fn sample_entry(word: &str) -> WordEntry {
        WordEntry {
            entry_type: "word_selection".to_string(),
            word: word.to_string(),
            word_explanation: Default::default(),
        }
    }

    /// 用单词列表创建处于起始位置的应用状态。
    /// Build application state at the first position from a list of words.
    fn application_with_words(words: &[&str]) -> ReciterApplication {
        ReciterApplication {
            word_entries: words.iter().map(|word| sample_entry(word)).collect(),
            current_position: 0,
            load_error: None,
        }
    }

    /// 验证“上一个”和“下一个”在两端都会停住。
    /// Check that previous and next both stop at the two ends.
    #[test]
    fn navigation_stops_at_both_ends() {
        let mut application = application_with_words(&["one", "two", "three"]);
        application.move_to_previous();
        assert_eq!(application.current_position, 0);
        application.move_to_next();
        application.move_to_next();
        assert_eq!(application.current_position, 2);
        application.move_to_next();
        assert_eq!(application.current_position, 2);
        application.move_to_previous();
        assert_eq!(application.current_position, 1);
    }

    /// 验证空词库移动两个方向都不会改变位置。
    /// Check that moving both ways keeps the position for an empty word bank.
    #[test]
    fn empty_bank_stays_at_zero() {
        let mut application = application_with_words(&[]);
        application.move_to_previous();
        application.move_to_next();
        assert_eq!(application.current_position, 0);
    }

    /// 验证随机排序保留全部词条，不丢失也不增加。
    /// Check that shuffling keeps every entry and adds none.
    #[test]
    fn shuffle_keeps_every_entry() {
        let mut word_entries = vec![
            sample_entry("one"),
            sample_entry("two"),
            sample_entry("three"),
            sample_entry("four"),
        ];
        let before: HashSet<String> = word_entries
            .iter()
            .map(|entry| entry.word.clone())
            .collect();
        ReciterApplication::shuffle_word_entries(&mut word_entries);
        let after: HashSet<String> = word_entries
            .iter()
            .map(|entry| entry.word.clone())
            .collect();
        assert_eq!(word_entries.len(), before.len());
        assert_eq!(after, before);
    }

    /// 用给定的词性、释义和单词创建词条，供界面文字检查使用。
    /// Build an entry with the given part of speech, explanation, and word for UI text checks.
    fn detailed_entry(word: &str, part_of_speech: &str, explanation: &str) -> WordEntry {
        let mut word_explanation: crate::json::WordExplanation = Default::default();
        word_explanation.insert(part_of_speech.to_string(), vec![explanation.to_string()]);
        WordEntry {
            entry_type: "word_selection".to_string(),
            word: word.to_string(),
            word_explanation,
        }
    }

    /// 收集一帧绘制结果中的全部文字。
    /// Collect every text drawn in one frame output.
    fn collect_shape_text(texts: &mut Vec<String>, shape: &egui::Shape) {
        match shape {
            egui::Shape::Text(text_shape) => texts.push(text_shape.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect_shape_text(texts, shape);
                }
            }
            _ => {}
        }
    }

    /// 运行一帧界面，并返回这一帧中绘制出来的全部文字。
    /// Run one interface frame and return every text drawn in that frame.
    fn run_ui_frame(application: &mut ReciterApplication) -> Vec<String> {
        let context = egui::Context::default();
        let mut application_frame = eframe::Frame::_new_kittest();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(720.0, 480.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |interface| {
            <ReciterApplication as eframe::App>::ui(application, interface, &mut application_frame);
        });

        let mut texts = Vec::new();
        for clipped_shape in &output.shapes {
            collect_shape_text(&mut texts, &clipped_shape.shape);
        }
        output.drop_without_applying_deltas();
        texts
    }

    /// 验证当前词条的单词、词性、释义和两个按钮文字都被绘制出来。
    /// Check that the current word, part of speech, explanation, and both buttons are drawn.
    #[test]
    fn ui_draws_word_and_explanation() {
        let mut application = ReciterApplication {
            word_entries: vec![detailed_entry("alpha", "noun", "第一个释义")],
            current_position: 0,
            load_error: None,
        };
        let texts = run_ui_frame(&mut application);

        assert!(texts.iter().any(|text| text == "alpha"));
        assert!(texts.iter().any(|text| text == "noun"));
        assert!(texts.iter().any(|text| text == "· 第一个释义"));
        assert!(texts.iter().any(|text| text == "上一个"));
        assert!(texts.iter().any(|text| text == "下一个"));
    }

    /// 验证错误文字和空词库提示按状态分别显示。
    /// Check that the error text and the empty-bank notice appear in their own states.
    #[test]
    fn ui_draws_error_or_empty_notice() {
        let mut application = ReciterApplication {
            word_entries: Vec::new(),
            current_position: 0,
            load_error: Some("无法读取词库文件".to_string()),
        };
        let texts = run_ui_frame(&mut application);
        assert!(texts.iter().any(|text| text == "无法读取词库文件"));
        assert!(!texts.iter().any(|text| text == "词库为空"));

        application.load_error = None;
        let texts = run_ui_frame(&mut application);
        assert!(texts.iter().any(|text| text == "词库为空"));
    }

    /// 验证随程序打包的中文字体已经注册，并包含测试用的中文字符。
    /// Check that the bundled Chinese font is registered and covers the test Chinese text.
    #[test]
    fn bundled_font_has_chinese_text() {
        let context = egui::Context::default();
        ReciterApplication::configure_chinese_font(&context);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(720.0, 480.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |_| {});
        let font_id = egui::FontId::proportional(16.0);
        assert!(context.fonts_mut(|fonts| fonts.has_glyphs(&font_id, "词库为空上一个下一个")));
        output.drop_without_applying_deltas();
    }
}
