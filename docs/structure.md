# 项目结构与文件说明

本文记录项目当前的文件结构，并在每个文件旁边说明它的作用。

```text
Reciter/
├── .gitignore                                      Git 的忽略规则文件，目前只忽略 target 构建目录。它不忽略源码、配置和字体。
├── Cargo.toml                                      Rust 包 reciter 的清单文件，记录包名、版本、edition 和五个直接依赖。界面使用 eframe 0.38，JSON 读取使用 serde 与 serde_json，随机排序使用 rand，词性顺序使用 indexmap。
├── assets/
│   └── fonts/
│       ├── NotoSansSC-Variable.ttf                 Noto Sans SC 开源可变字体，用于显示中文按钮、提示和释义。它通过 include_bytes! 编入程序。
│       └── OFL.txt                                  Noto Sans SC 字体附带的 SIL Open Font License 1.1 许可证原文。分发字体时需要保留这份文本。
├── src/
│   ├── main.rs                                     程序入口，设置窗口标题、初始大小和最小大小，然后启动 eframe 应用。窗口创建失败时，它把 eframe 的错误返回给运行时。
│   ├── application.rs                              定义 ReciterApplication，保存词条列表、当前位置和加载错误，并实现 eframe::App 的 ui 方法。它还负责启动时打乱词条、加载随程序打包的 Noto Sans SC 字体，并绘制单词、词性和释义。
│   ├── json.rs                                     JSON 模块的入口，声明 word_list 子模块。它重新导出 WordEntry、WordExplanation、WordLoadError 和 load_word_entries。
│   └── json/
│       └── word_list.rs                            定义 WordEntry、WordExplanation 和 WordLoadError，并提供 load_word_entries。它完成文件读取、JSON 解析、按 word_selection 过滤以及错误说明。
├── config/
│   ├── subjects/
│   │   └── english/
│   │       └── words.json                          第 1 阶段的示例词库，是一个词条数组，包含 treat、curious、maintain、schedule、benefit、perspective 六条词条。每条词条记录 type、word 和按词性分组的 word_explanation。
│   └── term_map/                                   术语映射目录，目前为空。它暂时没有对应的计划内容。
├── demo/
│   └── word_display/
│       ├── run.sh                                  词语显示示例的启动脚本。它会先切换到项目根目录，再执行 cargo run。
│       └── README.md                               示例程序的使用说明，列出运行方法和可以手工检查的内容。它还提醒修改词库前要先保存原内容。
└── docs/
    └── structure.md                                本文件，说明项目文件结构与每个文件的作用。每次完成改动后都需要同步更新。
```
