//! 常用操作命令：列表与保存的薄封装，存储逻辑在 `features::favorite`。

use crate::cores::types::CommandResult;
use crate::features::favorite::{self, Favorite, FavoriteMeta, SaveFavoriteResult};
use crate::features::rename::{RenameRule, RuleValidity};

/// 列出常用操作元数据（保存时间倒序），目录不存在时返回空列表
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn list_favorites(app: tauri::AppHandle) -> CommandResult<Vec<FavoriteMeta>> {
    Ok(favorite::list_favorites_in(&favorite::favorites_dir(&app)?))
}

/// 列出常用操作详情（含规则，供常用页展示与首页导入）
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn list_favorite_details(app: tauri::AppHandle) -> CommandResult<Vec<Favorite>> {
    Ok(favorite::list_favorite_details_in(
        &favorite::favorites_dir(&app)?,
    ))
}

/// 校验规则可用性（无需文件）：供编辑器实时提示与保存门禁
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn validate_rules(rules: Vec<RenameRule>) -> CommandResult<Vec<RuleValidity>> {
    Ok(favorite::validate_rules_in(&rules))
}

/// 删除指定常用及其文件；不存在返回假（幂等）
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn delete_favorite(app: tauri::AppHandle, name: String) -> CommandResult<bool> {
    Ok(favorite::delete_favorite_in(
        &favorite::favorites_dir(&app)?,
        &name,
    )?)
}

/// 保存常用操作；重名且未确认覆盖时报错，由前端先确认
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn save_favorite(
    app: tauri::AppHandle,
    name: String,
    rules: Vec<RenameRule>,
    overwrite: bool,
) -> CommandResult<SaveFavoriteResult> {
    Ok(favorite::save_favorite_to(
        &favorite::favorites_dir(&app)?,
        &name,
        &rules,
        overwrite,
    )?)
}
