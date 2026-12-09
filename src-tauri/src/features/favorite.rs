//! 常用操作存储：APPDATA 下 `favorites/` 目录，一常用一文件，供 `commands/favorite.rs` 调用。
//!
//! 文件名为清洗后的名称（非法字符替换为下划线），内容为带版本号的 JSON；
//! 重名按精确匹配判定，清洗碰撞加序号后缀。

use std::path::{Path, PathBuf};

use anyhow::Context;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::rename::{RenameRule, RuleValidity};

/// 常用操作存储子目录名
pub const FAVORITES_DIR_NAME: &str = "favorites";

/// 名称最大字符数（按 Unicode 标量值计）
const MAX_NAME_CHARS: usize = 50;

/// 文件名最大字符数（清洗后截断）
const MAX_FILE_STEM_CHARS: usize = 100;

/// 常用文件版本号
const FAVORITE_FILE_VERSION: u32 = 1;

/// 常用操作元数据：导入下拉的轻量展示
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteMeta {
    /// 显示名称
    pub name: String,
    /// 规则条数
    pub rule_count: u32,
    /// 保存时间（UTC RFC3339）
    pub saved_at: String,
}

/// 常用操作详情：名称、保存时间与完整规则
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Favorite {
    /// 显示名称
    pub name: String,
    /// 保存时间（UTC RFC3339）
    pub saved_at: String,
    /// 规则序列
    pub rules: Vec<RenameRule>,
}

/// 落盘文件结构：带版本号，预留后续迁移
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FavoriteFile {
    /// 文件版本号
    version: u32,
    /// 显示名称
    name: String,
    /// 保存时间（UTC RFC3339）
    saved_at: String,
    /// 规则序列
    rules: Vec<RenameRule>,
}

/// 保存结果
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveFavoriteResult {
    /// 保存的显示名称
    pub name: String,
    /// 是否覆盖了同名常用
    pub overwritten: bool,
}

/// 常用操作存储目录（APPDATA 下 `favorites/`），不存在即创建
pub fn favorites_dir(app: &tauri::AppHandle) -> anyhow::Result<PathBuf> {
    use tauri::Manager;

    let dir = app
        .path()
        .app_data_dir()
        .context("failed to resolve app data dir")?
        .join(FAVORITES_DIR_NAME);
    std::fs::create_dir_all(&dir).context("failed to create favorites dir")?;
    Ok(dir)
}

/// 校验显示名称：去空格后非空且不超长
fn checked_name(raw: &str) -> anyhow::Result<&str> {
    let name = raw.trim();
    if name.is_empty() {
        anyhow::bail!("favorite name is empty");
    }
    if name.chars().count() > MAX_NAME_CHARS {
        anyhow::bail!("favorite name is too long");
    }
    Ok(name)
}

/// 清洗为文件名主干：非法字符与控制字符替换为下划线，超长截断
fn sanitize_file_stem(name: &str) -> String {
    const RESERVED: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    let cleaned: String = name
        .chars()
        .map(|c| {
            if RESERVED.contains(&c) || c < '\u{20}' {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned.chars().count() <= MAX_FILE_STEM_CHARS {
        return cleaned;
    }
    cleaned.chars().take(MAX_FILE_STEM_CHARS).collect()
}

/// 读出全部合法文件（坏文件记日志后跳过），按保存时间倒序
fn read_all(dir: &Path) -> Vec<(FavoriteFile, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items: Vec<(FavoriteFile, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                log::warn!("跳过不可读的常用文件 {}: {error:#}", path.display());
                continue;
            }
        };
        match serde_json::from_str::<FavoriteFile>(&text) {
            Ok(file) => items.push((file, path)),
            Err(error) => {
                log::warn!("跳过损坏的常用文件 {}: {error:#}", path.display());
            }
        }
    }
    items.sort_by(|(a, _), (b, _)| b.saved_at.cmp(&a.saved_at));
    items
}

/// 列出常用操作元数据（保存时间倒序），目录不存在时返回空列表
pub fn list_favorites_in(dir: &Path) -> Vec<FavoriteMeta> {
    read_all(dir)
        .iter()
        .map(|(file, _)| FavoriteMeta {
            name: file.name.clone(),
            rule_count: u32::try_from(file.rules.len()).unwrap_or(u32::MAX),
            saved_at: file.saved_at.clone(),
        })
        .collect()
}

/// 列出常用操作详情（含规则，供常用页展示与首页导入）
pub fn list_favorite_details_in(dir: &Path) -> Vec<Favorite> {
    read_all(dir)
        .iter()
        .map(|(file, _)| Favorite {
            name: file.name.clone(),
            saved_at: file.saved_at.clone(),
            rules: file.rules.clone(),
        })
        .collect()
}

/// 写文件：带版本号的 JSON
fn write_file(path: &Path, name: &str, rules: &[RenameRule]) -> anyhow::Result<()> {
    let file = FavoriteFile {
        version: FAVORITE_FILE_VERSION,
        name: name.to_owned(),
        saved_at: Utc::now().to_rfc3339(),
        rules: rules.to_vec(),
    };
    let text = serde_json::to_string_pretty(&file).context("failed to serialize favorite")?;
    std::fs::write(path, text)
        .with_context(|| format!("failed to write favorite file {}", path.display()))?;
    Ok(())
}

/// 保存常用操作；重名且未确认覆盖时报错（前端已预检，此为护栏）
pub fn save_favorite_to(
    dir: &Path,
    raw_name: &str,
    rules: &[RenameRule],
    overwrite: bool,
) -> anyhow::Result<SaveFavoriteResult> {
    let name = checked_name(raw_name)?.to_owned();
    std::fs::create_dir_all(dir).context("failed to create favorites dir")?;
    let existing = read_all(dir);
    if let Some((_, path)) = existing.iter().find(|(file, _)| file.name == name) {
        if !overwrite {
            anyhow::bail!("duplicate favorite name: {name}");
        }
        write_file(path, &name, rules)?;
        return Ok(SaveFavoriteResult {
            name,
            overwritten: true,
        });
    }
    let stem = sanitize_file_stem(&name);
    let mut path = dir.join(format!("{stem}.json"));
    if path.exists() {
        // 清洗碰撞：显示名不同但落到同一文件名，加序号后缀
        let mut index = 2u32;
        loop {
            let candidate = dir.join(format!("{stem} ({index}).json"));
            if !candidate.exists() {
                path = candidate;
                break;
            }
            index = index.saturating_add(1);
            if index > 1000 {
                anyhow::bail!("too many colliding favorite files");
            }
        }
    }
    write_file(&path, &name, rules)?;
    Ok(SaveFavoriteResult {
        name,
        overwritten: false,
    })
}

/// 校验规则可用性（无需文件）：供编辑器实时提示与保存门禁，与预览引擎同源
pub fn validate_rules_in(rules: &[RenameRule]) -> Vec<RuleValidity> {
    rules.iter().map(super::rename::rule_validity).collect()
}

/// 删除指定常用及其文件；不存在返回假（幂等）
pub fn delete_favorite_in(dir: &Path, raw_name: &str) -> anyhow::Result<bool> {
    let name = checked_name(raw_name)?;
    let existing = read_all(dir);
    if let Some((_, path)) = existing.iter().find(|(file, _)| file.name == name) {
        std::fs::remove_file(path)
            .with_context(|| format!("failed to delete favorite file {}", path.display()))?;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::super::rename::FindReplaceParams;
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 规则构造
    fn rule(id: &str) -> RenameRule {
        RenameRule::PlainReplace(FindReplaceParams {
            id: id.to_owned(),
            enabled: true,
            find: "a".to_owned(),
            replace_with: "b".to_owned(),
            match_case: false,
        })
    }

    /// 唯一临时目录：进程标识 + 计数，测试间不互串
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1000);

    /// 空沙箱目录
    fn sandbox() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "renamer-studio-fav-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn save_and_list_round_trip() {
        let dir = sandbox();
        let report = save_favorite_to(&dir, "去水印", &[rule("r1")], false).unwrap();
        assert!(!report.overwritten);
        assert_eq!(report.name, "去水印");

        let metas = list_favorites_in(&dir);
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].name, "去水印");
        assert_eq!(metas[0].rule_count, 1);

        let details = list_favorite_details_in(&dir);
        assert_eq!(details.len(), 1);
        assert_eq!(details[0].rules.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn duplicate_without_overwrite_is_rejected() {
        let dir = sandbox();
        save_favorite_to(&dir, "常用", &[rule("r1")], false).unwrap();
        let result = save_favorite_to(&dir, "常用", &[rule("r2")], false);
        assert!(result.is_err());

        let report = save_favorite_to(&dir, "常用", &[rule("r2")], true).unwrap();
        assert!(report.overwritten);
        let details = list_favorite_details_in(&dir);
        assert_eq!(details.len(), 1);
        assert_eq!(details[0].rules.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn invalid_names_are_rejected() {
        let dir = sandbox();
        assert!(save_favorite_to(&dir, "   ", &[rule("r")], false).is_err());
        assert!(save_favorite_to(&dir, &"名".repeat(51), &[rule("r")], false).is_err());
        assert!(save_favorite_to(&dir, &"名".repeat(50), &[rule("r")], false).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn illegal_chars_are_sanitized_for_filename() {
        let dir = sandbox();
        save_favorite_to(&dir, "a/b:c", &[rule("r")], false).unwrap();
        assert!(dir.join("a_b_c.json").exists());
        let metas = list_favorites_in(&dir);
        assert_eq!(metas[0].name, "a/b:c");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_files_are_skipped() {
        let dir = sandbox();
        std::fs::write(dir.join("broken.json"), "{oops").unwrap();
        save_favorite_to(&dir, "好的", &[rule("r")], false).unwrap();
        assert_eq!(list_favorites_in(&dir).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_dir_lists_empty() {
        let dir = std::env::temp_dir().join(format!(
            "renamer-studio-fav-missing-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        assert!(list_favorites_in(&dir).is_empty());
        assert!(list_favorite_details_in(&dir).is_empty());
    }

    #[test]
    fn delete_removes_file_and_missing_is_false() {
        let dir = sandbox();
        save_favorite_to(&dir, "去水印", &[rule("r1")], false).unwrap();
        assert!(delete_favorite_in(&dir, "去水印").unwrap());
        assert!(list_favorites_in(&dir).is_empty());
        assert!(!delete_favorite_in(&dir, "去水印").unwrap());
        assert!(delete_favorite_in(&dir, "  ").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn validate_rules_flags_invalid_and_unsupported() {
        let rules = vec![
            rule("ok"),
            RenameRule::RegexReplace(FindReplaceParams {
                id: "bad".to_owned(),
                enabled: true,
                find: "([)".to_owned(),
                replace_with: "#".to_owned(),
                match_case: false,
            }),
            RenameRule::RegexReplace(FindReplaceParams {
                id: "unsupported".to_owned(),
                enabled: true,
                find: "\\d+".to_owned(),
                replace_with: "$&".to_owned(),
                match_case: false,
            }),
        ];
        let validity = validate_rules_in(&rules);
        assert_eq!(validity.len(), 3);
        assert!(validity[0].valid);
        assert!(!validity[0].unsupported_replacement);
        assert!(!validity[1].valid);
        assert!(validity[2].valid);
        assert!(validity[2].unsupported_replacement);
    }

    #[test]
    fn list_is_sorted_by_saved_time_descending() {
        let dir = sandbox();
        save_favorite_to(&dir, "旧的", &[rule("r")], false).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        save_favorite_to(&dir, "新的", &[rule("r")], false).unwrap();
        let metas = list_favorites_in(&dir);
        assert_eq!(metas.len(), 2);
        assert_eq!(metas[0].name, "新的");
        assert_eq!(metas[1].name, "旧的");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
