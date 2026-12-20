# 项目结构与文件说明

本文记录项目当前的文件结构，并在每个文件旁边说明它的作用。被 `.gitignore` 屏蔽的文件不列入本文件。

```text
Reciter/
├── .gitignore                                      Git 的忽略规则文件，用来排除构建产物和本地辅助文件。它不忽略源码、配置和字体。
├── Cargo.toml                                      Rust 包 reciter 的清单文件，记录包名、版本、edition 和五个直接依赖。界面使用 eframe 0.38，JSON 读取使用 serde 与 serde_json，随机排序使用 rand，词性顺序使用 indexmap。
├── assets/
│   └── fonts/
│       ├── NotoSansSC-Variable.ttf                 Noto Sans SC 开源可变字体，用于显示中文按钮、提示和释义。它通过 include_bytes! 编入程序。
│       └── OFL.txt                                  Noto Sans SC 字体附带的 SIL Open Font License 1.1 许可证原文。分发字体时需要保留这份文本。
├── src/
│   ├── main.rs                                     程序入口，设置窗口标题、初始大小和最小大小，然后启动 eframe 应用。窗口创建失败时，它把 eframe 的错误返回给运行时。
│   ├── application.rs                              定义 ReciterApplication，保存词条列表、当前位置、加载错误和词性映射表，并实现 eframe::App 的 ui 方法。它还负责启动时打乱词条、读取词性映射表、加载随程序打包的 Noto Sans SC 字体，并把词性缩写和用分号连接的释义并排绘制。
│   ├── json.rs                                     JSON 模块的入口，声明 word_list 和 term_map 两个子模块。它重新导出词条、词性映射表的类型、读取函数和错误类型。
│   └── json/
│       ├── word_list.rs                            定义 WordEntry、WordExplanation 和 WordLoadError，并提供 load_word_entries。它完成文件读取、JSON 解析、按 word_selection 过滤以及错误说明。
│       └── term_map.rs                             定义 PartOfSpeechMap 和 TermMapLoadError，并提供 load_term_map。它读取词性完整名称到缩写的映射表，并包含读取和解析的单元测试。
├── config/
│   ├── subjects/
│   │   └── english/
│   │       └── words.json                          第 1 阶段的示例词库，是一个词条数组，包含 treat、curious、maintain、schedule、benefit、perspective 六条词条。每条词条记录 type、word 和按词性分组的 word_explanation。
│   └── term_map/
│       └── class.json                              词性完整名称到缩写的映射表，包含 noun、verb、adjective、transitive verb 等 23 项。界面用这里的缩写显示词性，找不到对应项时使用原词性名称。
├── demo/
│   └── word_display/
│       ├── run.sh                                  词语显示示例的启动脚本。它会先切换到项目根目录，再执行 cargo run。
│       └── README.md                               示例程序的使用说明，列出运行方法和可以手工检查的内容。它说明词性缩写、并排显示和词性映射表的检查方法。
└── docs/
    └── structure.md                                本文件，说明项目文件结构与每个文件的作用。每次完成改动后都需要同步更新。
```
