//! 文件对话框插件初始化：供前端打开系统文件选择框（仅 `open` 命令）。
//!
//! 权限按最小授权只放行 `dialog:allow-open`（见 `capabilities/plugins.json`），
//! 保存 / 消息类对话框未启用，后续需要时再按命令逐个放行。

use tauri::Runtime;
use tauri::plugin::Plugin;

/// 文件对话框插件：前端 `src/libs/rename/file-picker.ts` 经 `open()` 选文件
pub fn init<R: Runtime>() -> impl Plugin<R> {
    tauri_plugin_dialog::init()
}
