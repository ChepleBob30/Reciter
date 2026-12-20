mod application;
mod json;

use eframe::egui;

/// 启动背词窗口，并在窗口创建失败时把错误返回给运行时。
/// Start the reciter window and return startup errors to the runtime.
fn main() -> eframe::Result {
    // 设置窗口标题、初始大小和最小大小。
    // Set the window title, initial size, and minimum size.
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 480.0])
            .with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Reciter",
        native_options,
        Box::new(|creation_context| {
            Ok(Box::new(application::ReciterApplication::new(
                creation_context,
            )))
        }),
    )
}
