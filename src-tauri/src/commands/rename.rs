//! 重命名命令：预览与应用的薄封装，引擎与预检在 `features::rename`。

use crate::cores::types::CommandResult;
use crate::features::rename::{
    self, ApplyReport, ExpectedName, FileItem, PreviewReport, RenameRule,
};

/// 计算预览：规则按序作用于主名，扩展名保持不变；非法正则的规则整条跳过
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn preview_names(files: Vec<FileItem>, rules: Vec<RenameRule>) -> CommandResult<PreviewReport> {
    Ok(rename::preview_names(&files, &rules))
}

/// 应用重命名：权威复算 → 期望比对 → 预检 → 逐项改名，任一步中止即零写盘
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn apply_rename(
    files: Vec<FileItem>,
    rules: Vec<RenameRule>,
    expected: Vec<ExpectedName>,
) -> CommandResult<ApplyReport> {
    Ok(rename::apply_rename(&files, &rules, &expected))
}
