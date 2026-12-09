//! 重命名业务：契约类型 + 纯函数预览引擎 + 写盘执行，供 `commands/rename.rs` 调用。
//!
//! 本模块是重命名语义的唯一真源：规则按序作用于主名，扩展名保持不变；
//! 非法正则的规则整条跳过并标 `valid: false`；含 JS 专有替换符的规则标
//! `unsupported_replacement: true` 并阻止应用。
//!
//! 写盘流程见 [`apply_rename`]：权威复算 → 期望比对 → 预检 → 逐项改名，
//! 任一步中止即零写盘。

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use anyhow::Context;
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use specta::Type;

/// 查找替换公共参数：作用于主名
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FindReplaceParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 查找文本或正则
    pub find: String,
    /// 替换为
    pub replace_with: String,
    /// 是否区分大小写
    pub match_case: bool,
}

/// 前后缀公共参数：作用于主名
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AffixParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 固定文本：空时整条跳过
    pub text: String,
}

/// 插入公共参数：作用于主名
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InsertParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 插入位置：0 表示开头，-1 表示结尾，超出范围贴靠两端
    pub position: i32,
    /// 插入文本：空时整条跳过
    pub text: String,
}

/// 重命名规则：常规查找按字面量匹配，正则查找按正则解释查找串，添加前后缀拼接固定文本，插入按位置拼接
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum RenameRule {
    /// 常规查找规则
    PlainReplace(FindReplaceParams),
    /// 正则查找规则
    RegexReplace(FindReplaceParams),
    /// 添加前缀规则
    AddPrefix(AffixParams),
    /// 添加后缀规则
    AddSuffix(AffixParams),
    /// 插入字符规则
    InsertText(InsertParams),
}

/// 规则公共字段访问：各参数结构体的 `id` / `enabled` 统一入口，新增规则类型时实现本特征即可
trait RuleParams {
    /// 规则唯一标识
    fn id(&self) -> &str;
    /// 是否参与预览与执行
    fn enabled(&self) -> bool;
}

impl RuleParams for FindReplaceParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for AffixParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for InsertParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

/// 规则行为：公共字段经 [`RuleParams`] 访问，语义按变体分支
impl RenameRule {
    /// 公共参数访问
    fn params(&self) -> &dyn RuleParams {
        match self {
            Self::PlainReplace(params) | Self::RegexReplace(params) => params,
            Self::AddPrefix(params) | Self::AddSuffix(params) => params,
            Self::InsertText(params) => params,
        }
    }

    /// 应用单条规则：空文本或非法正则时原样返回
    fn apply(&self, stem: &str) -> String {
        match self {
            Self::PlainReplace(params) => apply_replace(
                stem,
                &params.find,
                &params.replace_with,
                false,
                params.match_case,
            ),
            Self::RegexReplace(params) => apply_replace(
                stem,
                &params.find,
                &params.replace_with,
                true,
                params.match_case,
            ),
            Self::AddPrefix(params) => apply_affix(stem, &params.text, true),
            Self::AddSuffix(params) => apply_affix(stem, &params.text, false),
            Self::InsertText(params) => apply_insert(stem, params.position, &params.text),
        }
    }
}

/// 待重命名文件：目录与文件名分离存放
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileItem {
    /// 列表唯一标识
    pub id: String,
    /// 所在目录
    pub dir: String,
    /// 含扩展名的完整文件名
    pub name: String,
}

/// 预览冲突类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NameConflict {
    /// 重名
    Duplicate,
    /// 空文件名
    Empty,
    /// 非法字符
    IllegalChars,
    /// 仅大小写不同
    CaseOnly,
}

/// 预览行：原名、预览名与冲突标记
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRow {
    /// 对应文件标识
    pub id: String,
    /// 原文件名
    pub original: String,
    /// 应用规则后的文件名
    pub preview: String,
    /// 冲突标记
    pub conflicts: Vec<NameConflict>,
}

/// 单条规则的可用性：非法正则或含不支持的替换符时应用被阻止
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RuleValidity {
    /// 对应规则标识
    pub id: String,
    /// 正则能否编译（常规查找恒为真）
    pub valid: bool,
    /// 替换串是否含 JS 专有替换符
    pub unsupported_replacement: bool,
}

/// 预览报告：权威引擎一次算出的全部行与逐规则可用性
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewReport {
    /// 预览行
    pub rows: Vec<PreviewRow>,
    /// 逐规则可用性
    pub rule_validity: Vec<RuleValidity>,
}

/// 期望名：应用时前端送回上次展示的预览，后端复算比对，防 stale 下发
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExpectedName {
    /// 对应文件标识
    pub id: String,
    /// 前端上次展示的预览名
    pub preview: String,
}

/// 单文件执行结果
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileApplyResult {
    /// 对应文件标识
    pub id: String,
    /// 单文件结局
    pub outcome: FileOutcome,
    /// 失败时的技术细节（日志用，前端展示通用文案）
    pub detail: Option<String>,
}

/// 单文件结局
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "outcome", rename_all = "kebab-case")]
pub enum FileOutcome {
    /// 已改名
    Renamed,
    /// 新名与原名一致，跳过未动
    UnchangedIdentical,
    /// 改名失败
    Failed,
}

/// 预检中止原因：任一出现整单拒绝，零写盘
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum AbortReason {
    /// 复算结果与前端期望不一致（规则在预览飞行中被改）
    PreviewMismatch {
        /// 首个不一致的文件标识
        #[serde(rename = "firstId")]
        first_id: String,
    },
    /// 有启用的规则非法
    InvalidRule {
        /// 非法规则标识
        ids: Vec<String>,
    },
    /// 替换串含不支持的替换符
    UnsupportedReplacement {
        /// 相关规则标识
        ids: Vec<String>,
    },
    /// 预览出空文件名
    EmptyName {
        /// 相关文件标识
        ids: Vec<String>,
    },
    /// 预览含非法字符
    IllegalChars {
        /// 相关文件标识
        ids: Vec<String>,
    },
    /// 多文件映射到同一目标名
    Duplicate {
        /// 相关文件标识
        ids: Vec<String>,
    },
    /// 目标撞到同批另一源文件
    CrossCollision {
        /// 相关文件标识
        ids: Vec<String>,
    },
    /// 目标已被盘上未列入文件占用
    TargetExists {
        /// 相关文件标识
        ids: Vec<String>,
    },
}

/// 应用报告：预检中止或逐项执行结果
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ApplyReport {
    /// 是否进入写盘（预检中止时为假）
    pub executed: bool,
    /// 预检中止原因
    pub abort: Option<AbortReason>,
    /// 逐项执行结果（中止时为空）
    pub results: Vec<FileApplyResult>,
}

/// 中止报告构造
impl ApplyReport {
    /// 零写盘的中止报告
    const fn aborted(reason: AbortReason) -> Self {
        Self {
            executed: false,
            abort: Some(reason),
            results: Vec::new(),
        }
    }
}

/// 是否含非法字符：跨平台并集 + 控制字符（`0x00–0x1F`，与前端旧引擎一致）
fn has_illegal_chars(name: &str) -> bool {
    name.chars()
        .any(|c| matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c < '\u{20}')
}

/// 拆分主名与扩展名：无扩展或点开头无扩展名时扩展为空
fn split_stem_ext(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    }
}

/// 正则串是否可编译
fn is_regex_valid(pattern: &str) -> bool {
    RegexBuilder::new(pattern).build().is_ok()
}

/// 替换串中的 JS 专有替换符（`$&` / `$'` / `` $` `` / `$<`）：Rust 引擎按字面量处理，
/// 为避免用户误以为生效，预览时标出并阻止应用；`$$` 是合法转义，直接跳过配对
const fn has_unsupported_replacement(replace_with: &str) -> bool {
    let bytes = replace_with.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'$' && index + 1 < bytes.len() {
            match bytes[index + 1] {
                b'$' => index += 1,
                b'&' | b'\'' | b'`' | b'<' => return true,
                _ => {}
            }
        }
        index += 1;
    }
    false
}

/// 前缀后缀拼接：空文本原样返回
fn apply_affix(stem: &str, text: &str, is_prefix: bool) -> String {
    if text.is_empty() {
        return stem.to_owned();
    }
    if is_prefix {
        format!("{text}{stem}")
    } else {
        format!("{stem}{text}")
    }
}

/// 解析插入下标（按 Unicode 标量计）：0 表示开头，-1 表示结尾，超出范围贴靠两端
fn resolve_insert_index(len: usize, position: i32) -> usize {
    if position < 0 {
        // -1 表示结尾：len - (|p| - 1)，下溢贴靠开头
        let back = usize::try_from(position.unsigned_abs().saturating_sub(1)).unwrap_or(usize::MAX);
        len.saturating_sub(back)
    } else {
        let forward = usize::try_from(position).unwrap_or(usize::MAX);
        len.min(forward)
    }
}

/// 指定位置插入：空文本原样返回，按 Unicode 标量切分不断字节
fn apply_insert(stem: &str, position: i32, text: &str) -> String {
    if text.is_empty() {
        return stem.to_owned();
    }
    let index = resolve_insert_index(stem.chars().count(), position);
    let mut chars = stem.chars();
    let head: String = chars.by_ref().take(index).collect();
    let tail: String = chars.collect();
    format!("{head}{text}{tail}")
}

/// 查找替换：空查找串或非法正则时原样返回
fn apply_replace(
    stem: &str,
    find: &str,
    replace_with: &str,
    is_regex: bool,
    match_case: bool,
) -> String {
    if find.is_empty() {
        return stem.to_owned();
    }
    let pattern = if is_regex {
        find.to_owned()
    } else {
        regex::escape(find)
    };
    let Ok(regex) = RegexBuilder::new(&pattern)
        .case_insensitive(!match_case)
        .build()
    else {
        return stem.to_owned();
    };
    regex.replace_all(stem, replace_with).to_string()
}

/// 汇总预览名冲突：同目录下重名、空名、非法字符、仅大小写不同；
/// 不同目录同名不算冲突（写盘路径不同）。
fn collect_conflicts(files: &[FileItem], previews: &[String]) -> Vec<Vec<NameConflict>> {
    let mut exact_counts: HashMap<(&str, &str), usize> = HashMap::new();
    let mut folded_groups: HashMap<(&str, String), HashSet<&str>> = HashMap::new();
    for (file, preview) in files.iter().zip(previews.iter()) {
        *exact_counts
            .entry((file.dir.as_str(), preview.as_str()))
            .or_default() += 1;
        folded_groups
            .entry((file.dir.as_str(), preview.to_lowercase()))
            .or_default()
            .insert(preview.as_str());
    }
    previews
        .iter()
        .zip(files.iter())
        .map(|(preview, file)| {
            let mut conflicts = Vec::new();
            if preview.is_empty() {
                conflicts.push(NameConflict::Empty);
            }
            if has_illegal_chars(preview) {
                conflicts.push(NameConflict::IllegalChars);
            }
            if exact_counts
                .get(&(file.dir.as_str(), preview.as_str()))
                .copied()
                .unwrap_or(0)
                > 1
            {
                conflicts.push(NameConflict::Duplicate);
            } else if folded_groups
                .get(&(file.dir.as_str(), preview.to_lowercase()))
                .is_some_and(|group| group.len() > 1)
            {
                conflicts.push(NameConflict::CaseOnly);
            }
            conflicts
        })
        .collect()
}

/// 单条规则的可用性：正则非法标 `valid: false`，含 JS 专有替换符标 `unsupported_replacement`；
/// 普通查找的字面串恒合法，添加前后缀与插入字符恒可用
pub fn rule_validity(rule: &RenameRule) -> RuleValidity {
    match rule {
        RenameRule::PlainReplace(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: has_unsupported_replacement(&params.replace_with),
        },
        RenameRule::RegexReplace(params) => {
            let valid = params.find.is_empty() || is_regex_valid(&params.find);
            RuleValidity {
                id: params.id.clone(),
                valid,
                unsupported_replacement: has_unsupported_replacement(&params.replace_with),
            }
        }
        RenameRule::AddPrefix(params) | RenameRule::AddSuffix(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::InsertText(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
    }
}

/// 计算预览：启用的规则按序生效
pub fn preview_names(files: &[FileItem], rules: &[RenameRule]) -> PreviewReport {
    let enabled: Vec<&RenameRule> = rules
        .iter()
        .filter(|rule| rule.params().enabled())
        .collect();
    let mut stems: Vec<String> = Vec::with_capacity(files.len());
    let mut previews: Vec<String> = Vec::with_capacity(files.len());
    for file in files {
        let (stem, ext) = split_stem_ext(&file.name);
        let next = enabled
            .iter()
            .fold(stem.to_owned(), |current, rule| rule.apply(&current));
        stems.push(next.clone());
        previews.push(format!("{next}{ext}"));
    }
    let conflict_lists = collect_conflicts(files, &previews);
    let rows = files
        .iter()
        .zip(stems.iter().zip(previews).zip(conflict_lists))
        .map(|(file, ((stem, preview), mut conflicts))| {
            if stem.is_empty() && !conflicts.contains(&NameConflict::Empty) {
                conflicts.insert(0, NameConflict::Empty);
            }
            PreviewRow {
                id: file.id.clone(),
                original: file.name.clone(),
                preview,
                conflicts,
            }
        })
        .collect();
    PreviewReport {
        rows,
        rule_validity: rules.iter().map(rule_validity).collect(),
    }
}

/// 源文件绝对路径（按传入的目录与文件名直拼，不做规范化）
fn source_path(file: &FileItem) -> PathBuf {
    PathBuf::from(&file.dir).join(&file.name)
}

/// 目标路径规划：源路径、目标路径与需改动的标识
struct TargetPlan<'a> {
    /// 文件标识到源路径
    sources: HashMap<&'a str, PathBuf>,
    /// 文件标识到目标路径
    targets: HashMap<&'a str, PathBuf>,
    /// 目标与源不同的标识（跳过不动的不在内）
    changed_ids: Vec<&'a str>,
}

/// 规划目标路径并挑出需改动的项
fn plan_targets<'a>(files: &'a [FileItem], rows: &'a [PreviewRow]) -> TargetPlan<'a> {
    let mut sources: HashMap<&str, PathBuf> = HashMap::with_capacity(files.len());
    for file in files {
        sources.insert(file.id.as_str(), source_path(file));
    }
    let mut targets: HashMap<&str, PathBuf> = HashMap::with_capacity(files.len());
    for (file, row) in files.iter().zip(rows.iter()) {
        let mut target = PathBuf::from(&file.dir);
        target.push(&row.preview);
        targets.insert(file.id.as_str(), target);
    }
    let changed_ids: Vec<&str> = targets
        .iter()
        .filter(|(id, target)| sources.get(*id).is_none_or(|source| source != *target))
        .map(|(id, _)| *id)
        .collect();
    TargetPlan {
        sources,
        targets,
        changed_ids,
    }
}

/// 可用性复检：前端已禁用应用按钮，后端不信任前端再拦一次
fn check_rule_usability(report: &PreviewReport, rules: &[RenameRule]) -> Option<AbortReason> {
    let invalid: Vec<String> = report
        .rule_validity
        .iter()
        .filter(|item| {
            !item.valid
                && rules
                    .iter()
                    .any(|rule| rule.params().id() == item.id && rule.params().enabled())
        })
        .map(|item| item.id.clone())
        .collect();
    if !invalid.is_empty() {
        return Some(AbortReason::InvalidRule { ids: invalid });
    }
    let unsupported: Vec<String> = report
        .rule_validity
        .iter()
        .filter(|item| item.unsupported_replacement)
        .map(|item| item.id.clone())
        .collect();
    if unsupported.is_empty() {
        None
    } else {
        Some(AbortReason::UnsupportedReplacement { ids: unsupported })
    }
}

/// 预览名维度的预检（空名 / 非法字符 / 同目录重名，同组全部标出，前端好定位）
fn check_preview_names(changed_rows: &[&PreviewRow], files: &[FileItem]) -> Option<AbortReason> {
    let empty: Vec<String> = changed_rows
        .iter()
        .filter(|row| {
            let (stem, _) = split_stem_ext(&row.preview);
            stem.is_empty()
        })
        .map(|row| row.id.clone())
        .collect();
    if !empty.is_empty() {
        return Some(AbortReason::EmptyName { ids: empty });
    }
    let illegal: Vec<String> = changed_rows
        .iter()
        .filter(|row| has_illegal_chars(&row.preview))
        .map(|row| row.id.clone())
        .collect();
    if !illegal.is_empty() {
        return Some(AbortReason::IllegalChars { ids: illegal });
    }
    let dir_of: HashMap<&str, &str> = files
        .iter()
        .map(|file| (file.id.as_str(), file.dir.as_str()))
        .collect();
    let mut groups: HashMap<(&str, &str), Vec<String>> = HashMap::new();
    for row in changed_rows {
        let dir = dir_of.get(row.id.as_str()).copied().unwrap_or("");
        groups
            .entry((dir, row.preview.as_str()))
            .or_default()
            .push(row.id.clone());
    }
    let ids: Vec<String> = groups
        .values()
        .filter(|ids| ids.len() > 1)
        .flatten()
        .cloned()
        .collect();
    if ids.is_empty() {
        None
    } else {
        Some(AbortReason::Duplicate { ids })
    }
}

/// 文件系统维度的预检（撞到同批另一源文件 / 被盘上未列入文件占用）
fn check_fs_targets(plan: &TargetPlan) -> Option<AbortReason> {
    let source_set: HashSet<&PathBuf> = plan.sources.values().collect();
    let mut cross: Vec<String> = Vec::new();
    let mut exists: Vec<String> = Vec::new();
    for id in &plan.changed_ids {
        let target = &plan.targets[*id];
        let source = &plan.sources[*id];
        if source_set.contains(target) && target != source {
            cross.push((*id).to_owned());
        } else if target.exists() {
            exists.push((*id).to_owned());
        }
    }
    if !cross.is_empty() {
        Some(AbortReason::CrossCollision { ids: cross })
    } else if exists.is_empty() {
        None
    } else {
        Some(AbortReason::TargetExists { ids: exists })
    }
}

/// 应用重命名：权威复算 → 期望比对 → 预检 → 逐项改名，任一步中止即零写盘
pub fn apply_rename(
    files: &[FileItem],
    rules: &[RenameRule],
    expected: &[ExpectedName],
) -> ApplyReport {
    let report = preview_names(files, rules);

    // 期望比对：规则在预览飞行中被改则整单拒绝
    let expected_map: HashMap<&str, &str> = expected
        .iter()
        .map(|item| (item.id.as_str(), item.preview.as_str()))
        .collect();
    if let Some(first) = report.rows.iter().find(|row| {
        expected_map
            .get(row.id.as_str())
            .is_none_or(|want| **want != row.preview)
    }) {
        return ApplyReport::aborted(AbortReason::PreviewMismatch {
            first_id: first.id.clone(),
        });
    }
    if let Some(reason) = check_rule_usability(&report, rules) {
        return ApplyReport::aborted(reason);
    }

    let plan = plan_targets(files, &report.rows);
    let changed_rows: Vec<&PreviewRow> = report
        .rows
        .iter()
        .filter(|row| plan.changed_ids.contains(&row.id.as_str()))
        .collect();
    if let Some(reason) = check_preview_names(&changed_rows, files) {
        return ApplyReport::aborted(reason);
    }
    if let Some(reason) = check_fs_targets(&plan) {
        return ApplyReport::aborted(reason);
    }

    // 逐项执行：顺序即列表顺序，部分失败不回滚，如实上报
    let mut results = Vec::with_capacity(files.len());
    for file in files {
        let source = &plan.sources[file.id.as_str()];
        let target = &plan.targets[file.id.as_str()];
        if source == target {
            results.push(FileApplyResult {
                id: file.id.clone(),
                outcome: FileOutcome::UnchangedIdentical,
                detail: None,
            });
            continue;
        }
        match std::fs::rename(source, target)
            .with_context(|| format!("{} -> {}", source.display(), target.display()))
        {
            Ok(()) => results.push(FileApplyResult {
                id: file.id.clone(),
                outcome: FileOutcome::Renamed,
                detail: None,
            }),
            Err(error) => results.push(FileApplyResult {
                id: file.id.clone(),
                outcome: FileOutcome::Failed,
                detail: Some(format!("{error:#}")),
            }),
        }
    }
    ApplyReport {
        executed: true,
        abort: None,
        results,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 规则构造：测试内直拼参数结构
    fn plain(id: &str, find: &str, replace_with: &str, match_case: bool) -> RenameRule {
        RenameRule::PlainReplace(FindReplaceParams {
            id: id.to_owned(),
            enabled: true,
            find: find.to_owned(),
            replace_with: replace_with.to_owned(),
            match_case,
        })
    }

    /// 文件构造：测试内直拼
    fn file(id: &str, name: &str) -> FileItem {
        file_in(id, "", name)
    }

    /// 文件构造：指定目录
    fn file_in(id: &str, dir: &str, name: &str) -> FileItem {
        FileItem {
            id: id.to_owned(),
            dir: dir.to_owned(),
            name: name.to_owned(),
        }
    }

    /// 断言预览名
    fn previews(files: &[FileItem], rules: &[RenameRule]) -> Vec<String> {
        preview_names(files, rules)
            .rows
            .iter()
            .map(|row| row.preview.clone())
            .collect()
    }

    #[test]
    fn contract_shape_uses_kebab_case_tags() {
        let value: Value = serde_json::to_value(plain("r", "a", "b", false)).unwrap();
        assert_eq!(value["type"], Value::String("plain-replace".to_owned()));
        assert_eq!(value["matchCase"], Value::Bool(false));
        assert_eq!(value["replaceWith"], Value::String("b".to_owned()));
    }

    #[test]
    fn plain_replace_ignores_case_by_default() {
        let rows = preview_names(
            &[file("1", "img_01.jpg")],
            &[plain("r", "IMG", "pic", false)],
        );
        assert_eq!(rows.rows[0].preview, "pic_01.jpg");
    }

    #[test]
    fn match_case_switch_takes_effect() {
        let rows = preview_names(
            &[file("1", "img_01.jpg")],
            &[plain("r", "IMG", "pic", true)],
        );
        assert_eq!(rows.rows[0].preview, "img_01.jpg");
    }

    #[test]
    fn regex_replace_applies_groups() {
        let rule = RenameRule::RegexReplace(FindReplaceParams {
            id: "r".to_owned(),
            enabled: true,
            find: "(\\d+)".to_owned(),
            replace_with: "#$1".to_owned(),
            match_case: false,
        });
        let rows = preview_names(&[file("1", "img01.jpg")], &[rule]);
        assert_eq!(rows.rows[0].preview, "img#01.jpg");
    }

    #[test]
    fn invalid_regex_is_skipped_and_flagged() {
        let rule = RenameRule::RegexReplace(FindReplaceParams {
            id: "r".to_owned(),
            enabled: true,
            find: "([)".to_owned(),
            replace_with: "#".to_owned(),
            match_case: false,
        });
        let report = preview_names(&[file("1", "img01.jpg")], &[rule]);
        assert_eq!(report.rows[0].preview, "img01.jpg");
        assert!(!report.rule_validity[0].valid);
    }

    #[test]
    fn js_only_placeholders_are_flagged() {
        assert!(has_unsupported_replacement("$&"));
        assert!(has_unsupported_replacement("x$'y"));
        assert!(!has_unsupported_replacement("$1-$name-$$"));
        let report = preview_names(&[file("1", "a.jpg")], &[plain("r", "a", "$&", false)]);
        assert!(report.rule_validity[0].unsupported_replacement);
    }

    #[test]
    fn empty_find_is_noop() {
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[plain("r", "", "x", false)]),
            vec!["a.jpg".to_owned()]
        );
    }

    #[test]
    fn rules_compose_in_sequence() {
        let rows = previews(
            &[file("1", "a.jpg")],
            &[plain("r", "a", "b", false), plain("x", "b", "x_", false)],
        );
        assert_eq!(rows, vec!["x_.jpg".to_owned()]);
    }

    #[test]
    fn disabled_rules_are_ignored() {
        let mut rule = plain("r", "a", "b", false);
        if let RenameRule::PlainReplace(params) = &mut rule {
            params.enabled = false;
        }
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[rule]),
            vec!["a.jpg".to_owned()]
        );
    }

    /// 前缀规则构造
    fn prefix(id: &str, text: &str) -> RenameRule {
        RenameRule::AddPrefix(AffixParams {
            id: id.to_owned(),
            enabled: true,
            text: text.to_owned(),
        })
    }

    /// 后缀规则构造
    fn suffix(id: &str, text: &str) -> RenameRule {
        RenameRule::AddSuffix(AffixParams {
            id: id.to_owned(),
            enabled: true,
            text: text.to_owned(),
        })
    }

    /// 插入规则构造
    fn insert(id: &str, position: i32, text: &str) -> RenameRule {
        RenameRule::InsertText(InsertParams {
            id: id.to_owned(),
            enabled: true,
            position,
            text: text.to_owned(),
        })
    }

    #[test]
    fn affix_rules_prepend_and_append() {
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[prefix("p", "new_")]),
            vec!["new_a.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[suffix("s", "_v2")]),
            vec!["a_v2.jpg".to_owned()]
        );
    }

    #[test]
    fn empty_affix_text_is_noop() {
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[prefix("p", "")]),
            vec!["a.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[insert("i", 1, "")]),
            vec!["a.jpg".to_owned()]
        );
    }

    #[test]
    fn insert_respects_positions() {
        // 0 表示开头，1 表示第一个字符之后
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", 0, "X")]),
            vec!["Xabc.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", 1, "X")]),
            vec!["aXbc.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", 2, "X")]),
            vec!["abXc.jpg".to_owned()]
        );
        // -1 表示结尾
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", -1, "X")]),
            vec!["abcX.jpg".to_owned()]
        );
        // 超出范围贴靠两端
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", 99, "X")]),
            vec!["abcX.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[insert("i", -99, "X")]),
            vec!["Xabc.jpg".to_owned()]
        );
    }

    #[test]
    fn insert_counts_unicode_scalars_not_bytes() {
        assert_eq!(
            previews(&[file("1", "文件.txt")], &[insert("i", 1, "X")]),
            vec!["文X件.txt".to_owned()]
        );
    }

    #[test]
    fn affix_and_insert_compose_with_replace() {
        let rows = previews(
            &[file("1", "a.jpg")],
            &[prefix("p", "x_"), insert("i", -1, "_v2")],
        );
        assert_eq!(rows, vec!["x_a_v2.jpg".to_owned()]);
    }

    #[test]
    fn affix_and_insert_are_always_valid() {
        let report = preview_names(
            &[file("1", "a.jpg")],
            &[prefix("p", "x"), suffix("s", "y"), insert("i", 0, "z")],
        );
        assert!(report.rule_validity.iter().all(|item| item.valid));
        assert!(
            report
                .rule_validity
                .iter()
                .all(|item| !item.unsupported_replacement)
        );
    }

    #[test]
    fn conflicts_cover_duplicate_case_only_empty_and_illegal() {
        let rule = plain("r", "a", "x", false);
        let rows = preview_names(&[file("1", "a.jpg"), file("2", "x.jpg")], &[rule]);
        assert!(rows.rows[0].conflicts.contains(&NameConflict::Duplicate));

        let rows = preview_names(&[file("1", "A.jpg"), file("2", "a.jpg")], &[]);
        assert_eq!(rows.rows[0].conflicts, vec![NameConflict::CaseOnly]);

        let rows = preview_names(&[file("1", "a.jpg")], &[plain("e", "a", "", false)]);
        assert!(rows.rows[0].conflicts.contains(&NameConflict::Empty));

        let rows = preview_names(&[file("1", "a.jpg")], &[plain("i", "a", "x/y", false)]);
        assert!(rows.rows[0].conflicts.contains(&NameConflict::IllegalChars));
    }

    #[test]
    fn different_directories_with_same_name_are_not_duplicates() {
        let files = vec![
            file_in("1", "/tmp/one", "a.jpg"),
            file_in("2", "/tmp/two", "a.jpg"),
        ];
        let rows = preview_names(&files, &[]);
        assert_eq!(rows.rows[0].conflicts, []);
        assert_eq!(rows.rows[1].conflicts, []);
    }

    #[test]
    fn split_stem_ext_handles_edge_cases() {
        assert_eq!(split_stem_ext("photo.jpg"), ("photo", ".jpg"));
        assert_eq!(split_stem_ext("README"), ("README", ""));
        assert_eq!(split_stem_ext(".gitignore"), (".gitignore", ""));
        assert_eq!(split_stem_ext("archive.tar.gz"), ("archive.tar", ".gz"));
    }

    /// 唯一临时目录：进程标识 + 计数，测试间不互串
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    /// 建 hermetic 沙箱并写入给定文件，返回目录
    fn sandbox(names: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "renamer-studio-test-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for name in names {
            std::fs::write(dir.join(name), "data").unwrap();
        }
        dir
    }

    /// 沙箱文件构造
    fn sandbox_file(dir: &std::path::Path, id: &str, name: &str) -> FileItem {
        FileItem {
            id: id.to_owned(),
            dir: dir.to_str().unwrap().to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn apply_renames_files_end_to_end() {
        let dir = sandbox(&["a.txt", "b.txt"]);
        let files = vec![
            sandbox_file(&dir, "1", "a.txt"),
            sandbox_file(&dir, "2", "b.txt"),
        ];
        let rules = vec![plain("r", "a", "x", false)];
        // 期望用权威预览现算，模拟前端"展示即所传"
        let expected: Vec<ExpectedName> = preview_names(&files, &rules)
            .rows
            .iter()
            .map(|row| ExpectedName {
                id: row.id.clone(),
                preview: row.preview.clone(),
            })
            .collect();
        let report = apply_rename(&files, &rules, &expected);
        assert!(report.executed);
        assert!(report.abort.is_none());
        assert!(dir.join("x.txt").exists());
        assert!(!dir.join("a.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn apply_rejects_stale_expected() {
        let dir = sandbox(&["a.txt"]);
        let files = vec![sandbox_file(&dir, "1", "a.txt")];
        let rules = vec![plain("r", "a", "x", false)];
        let expected = vec![ExpectedName {
            id: "1".to_owned(),
            preview: "stale.txt".to_owned(),
        }];
        let report = apply_rename(&files, &rules, &expected);
        assert!(!report.executed);
        assert!(matches!(
            report.abort,
            Some(AbortReason::PreviewMismatch { .. })
        ));
        assert!(dir.join("a.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn apply_rejects_duplicate_targets() {
        let dir = sandbox(&["a.txt", "b.txt"]);
        let files = vec![
            sandbox_file(&dir, "1", "a.txt"),
            sandbox_file(&dir, "2", "b.txt"),
        ];
        let rules = vec![RenameRule::RegexReplace(FindReplaceParams {
            id: "r".to_owned(),
            enabled: true,
            find: "(a|b)".to_owned(),
            replace_with: "x".to_owned(),
            match_case: false,
        })];
        let expected: Vec<ExpectedName> = preview_names(&files, &rules)
            .rows
            .iter()
            .map(|row| ExpectedName {
                id: row.id.clone(),
                preview: row.preview.clone(),
            })
            .collect();
        let report = apply_rename(&files, &rules, &expected);
        assert!(!report.executed);
        assert!(matches!(report.abort, Some(AbortReason::Duplicate { .. })));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn apply_rejects_cross_collision() {
        let dir = sandbox(&["a.txt", "x.txt"]);
        let files = vec![
            sandbox_file(&dir, "1", "a.txt"),
            sandbox_file(&dir, "2", "x.txt"),
        ];
        let rules = vec![plain("r", "a", "x", false)];
        let expected: Vec<ExpectedName> = preview_names(&files, &rules)
            .rows
            .iter()
            .map(|row| ExpectedName {
                id: row.id.clone(),
                preview: row.preview.clone(),
            })
            .collect();
        let report = apply_rename(&files, &rules, &expected);
        assert!(!report.executed);
        assert!(matches!(
            report.abort,
            Some(AbortReason::CrossCollision { .. })
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn apply_allows_same_target_name_in_different_directories() {
        let dir = sandbox(&[]);
        let sub1 = dir.join("one");
        let sub2 = dir.join("two");
        std::fs::create_dir_all(&sub1).unwrap();
        std::fs::create_dir_all(&sub2).unwrap();
        std::fs::write(sub1.join("a.txt"), "data").unwrap();
        std::fs::write(sub2.join("a.txt"), "data").unwrap();
        let files = vec![
            sandbox_file(&sub1, "1", "a.txt"),
            sandbox_file(&sub2, "2", "a.txt"),
        ];
        let rules = vec![plain("r", "a", "x", false)];
        let expected: Vec<ExpectedName> = preview_names(&files, &rules)
            .rows
            .iter()
            .map(|row| ExpectedName {
                id: row.id.clone(),
                preview: row.preview.clone(),
            })
            .collect();
        let report = apply_rename(&files, &rules, &expected);
        assert!(report.executed);
        assert!(report.abort.is_none());
        assert!(sub1.join("x.txt").exists());
        assert!(sub2.join("x.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
