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
use std::sync::OnceLock;

use anyhow::Context;
use chrono::{DateTime, Local};
use ferrous_opencc::{OpenCC, config::BuiltinConfig};
use pinyin::ToPinyin;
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

/// 序号公共参数：按文件在列表中的位置编号
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SerialParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 序号格式：`#N` 为序号占位符，空时整条跳过
    pub format: String,
    /// 起始值
    pub start: i32,
    /// 步长：允许负数与零
    pub step: i32,
    /// 最小宽度：不足左补零，超出不截断
    pub digits: u32,
    /// 插入位置：0 表示开头，-1 表示结尾，超出范围贴靠两端
    pub position: i32,
}

/// 替换为序号公共参数：整名替换为格式化序号
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SerialReplaceParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 序号格式：`#N` 为序号占位符，空时整条跳过
    pub format: String,
    /// 起始值
    pub start: i32,
    /// 步长：允许负数与零
    pub step: i32,
    /// 最小宽度：不足左补零，超出不截断
    pub digits: u32,
}

/// 序号补齐目标：补齐第几个数字串
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum SerialPadTarget {
    /// 末尾数字串
    Trailing,
    /// 首个数字串
    Leading,
}

/// 序号补齐公共参数：规范已有数字串的宽度，不改变数字本身
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SerialPadParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 补齐哪个数字串
    pub target: SerialPadTarget,
    /// 最小宽度：不足左补零，超出不截断
    pub digits: u32,
}

/// 查找删除方式：文本按字面量匹配，正则按正则解释
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum FindDeleteMode {
    /// 文本查找
    Text,
    /// 正则查找
    Regex,
}

/// 查找删除公共参数：查到即删，作用于主名
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FindDeleteParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 查找方式
    pub mode: FindDeleteMode,
    /// 查找内容：空时整条跳过
    pub content: String,
    /// 是否区分大小写
    pub match_case: bool,
}

/// 区间公共参数：起止均按插入坐标（0 表示开头，-1 表示结尾），超界贴靠两端
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RangeParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 区间起点
    pub start: i32,
    /// 区间终点
    pub end: i32,
}

/// 类型删除公共参数：勾选类别即删，全假时整条跳过
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TypeDeleteParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 删除 ASCII 数字
    pub digits: bool,
    /// 删除 ASCII 字母
    pub letters: bool,
    /// 删除空白字符
    pub whitespace: bool,
    /// 删除符号：补集语义（非字母数字、非空白、非中文）
    pub symbols: bool,
    /// 删除中文汉字（CJK 主块 + 扩展 A）
    pub chinese: bool,
}

/// 简繁转换方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ChineseDirection {
    /// 简体转繁体
    ToTraditional,
    /// 繁体转简体
    ToSimplified,
}

/// 简繁转换公共参数：短语级转换，非中文原样透传
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChineseConvertParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 转换方向
    pub direction: ChineseDirection,
}

/// 大小写转换模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum CaseMode {
    /// 全部大写
    Upper,
    /// 全部小写
    Lower,
    /// 大小写反转
    Toggle,
    /// 首字母大写（其余不动）
    Capitalize,
    /// 词首字母大写（按空白分词，其余不动）
    Title,
}

/// 大小写转换公共参数：作用于主名
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CaseConvertParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 转换模式
    pub mode: CaseMode,
}

/// 全角半角转换方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum WidthMode {
    /// 转半角
    ToHalf,
    /// 转全角
    ToFull,
}

/// 全角半角转换公共参数：可打印 ASCII 与 U+FF01–U+FF5E 互转，空格与 U+3000 互转
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WidthConvertParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 转换方向
    pub mode: WidthMode,
}

/// 拼音格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum PinyinFormat {
    /// 全小写
    Lower,
    /// 全大写
    Upper,
    /// 每字首字母大写
    Each,
    /// 仅整体首字母大写
    First,
}

/// 中文拼音转换公共参数：无声调全拼，多音字取默认读音，非中文原样透传
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PinyinParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 拼音格式
    pub format: PinyinFormat,
    /// 分隔符：只垫在相邻两字拼音之间，默认为空
    pub separator: String,
}

/// 插入动态值公共参数：模板渲染后按位置拼接
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InsertDynamicParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 动态模板：`{now}` 等占位符，空时整条跳过
    pub template: String,
    /// 插入位置：0 表示开头，-1 表示结尾，超出范围贴靠两端
    pub position: i32,
}

/// 替换为动态值公共参数：整名替换为模板渲染结果
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceDynamicParams {
    /// 规则唯一标识
    pub id: String,
    /// 是否参与预览与执行
    pub enabled: bool,
    /// 动态模板：`{now}` 等占位符，空时整条跳过
    pub template: String,
}

/// 重命名规则：常规查找按字面量匹配，正则查找按正则解释查找串，添加前后缀拼接固定文本，插入按位置拼接，删除裁剪按区间或类别精简主名，字符转换规范文本形态，动态模板注入时间与文件属性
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
    /// 插入序号规则：按文件在列表中的位置编号
    SerialNumber(SerialParams),
    /// 替换为序号规则：整名替换为格式化序号
    SerialReplace(SerialReplaceParams),
    /// 序号补齐规则：规范已有数字串的宽度，不改变数字本身
    SerialPad(SerialPadParams),
    /// 查找删除规则：查到即删
    FindDelete(FindDeleteParams),
    /// 区间删除规则：删除起止区间内的文本，起止相等时原样返回
    RangeDelete(RangeParams),
    /// 区间裁剪规则：仅保留起止区间内的文本，起止相等时返回空串
    RangeKeep(RangeParams),
    /// 类型删除规则：删除勾选的字符类别，全假时原样返回
    TypeDelete(TypeDeleteParams),
    /// 简繁转换规则：短语级转换
    ChineseConvert(ChineseConvertParams),
    /// 大小写转换规则：英文字母大小写转换
    CaseConvert(CaseConvertParams),
    /// 全角半角转换规则：标点符号全角半角转换
    WidthConvert(WidthConvertParams),
    /// 中文拼音转换规则：中文转无声调全拼
    PinyinConvert(PinyinParams),
    /// 插入动态值规则：模板渲染后按位置拼接
    InsertDynamic(InsertDynamicParams),
    /// 替换为动态值规则：整名替换为模板渲染结果
    ReplaceDynamic(ReplaceDynamicParams),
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

impl RuleParams for SerialParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for SerialReplaceParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for SerialPadParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for FindDeleteParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for RangeParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for TypeDeleteParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for ChineseConvertParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for CaseConvertParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for WidthConvertParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for PinyinParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for InsertDynamicParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl RuleParams for ReplaceDynamicParams {
    fn id(&self) -> &str {
        &self.id
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

/// 单条规则应用上下文：序号取值与动态模板渲染共用
struct RuleApplyContext<'a> {
    /// 文件在列表中的位置
    index: usize,
    /// 本次预览统一的当前时间（本地时区，同批文件保持一致）
    now: &'a DateTime<Local>,
    /// 文件系统快照：动态规则启用时采集，缺席即视作元数据缺失
    fs: Option<FsMeta>,
    /// 不含点的扩展名
    ext: &'a str,
    /// 直接父目录名
    parent: &'a str,
}

/// 规则行为：公共字段经 [`RuleParams`] 访问，语义按变体分支
impl RenameRule {
    /// 公共参数访问
    fn params(&self) -> &dyn RuleParams {
        match self {
            Self::PlainReplace(params) | Self::RegexReplace(params) => params,
            Self::AddPrefix(params) | Self::AddSuffix(params) => params,
            Self::InsertText(params) => params,
            Self::SerialNumber(params) => params,
            Self::SerialReplace(params) => params,
            Self::SerialPad(params) => params,
            Self::FindDelete(params) => params,
            Self::RangeDelete(params) | Self::RangeKeep(params) => params,
            Self::TypeDelete(params) => params,
            Self::ChineseConvert(params) => params,
            Self::CaseConvert(params) => params,
            Self::WidthConvert(params) => params,
            Self::PinyinConvert(params) => params,
            Self::InsertDynamic(params) => params,
            Self::ReplaceDynamic(params) => params,
        }
    }

    /// 应用单条规则：空文本或非法正则时原样返回；序号按文件在列表中的位置取值
    fn apply(&self, stem: &str, context: &RuleApplyContext) -> String {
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
            Self::SerialNumber(params) => apply_serial(
                stem,
                &params.format,
                serial_value(params.start, params.step, context.index),
                params.digits,
                params.position,
            ),
            Self::SerialReplace(params) => apply_serial_replace(
                stem,
                &params.format,
                serial_value(params.start, params.step, context.index),
                params.digits,
            ),
            Self::SerialPad(params) => apply_serial_pad(stem, params.target, params.digits),
            Self::FindDelete(params) => {
                apply_find_delete(stem, params.mode, &params.content, params.match_case)
            }
            Self::RangeDelete(params) => apply_range_delete(stem, params.start, params.end),
            Self::RangeKeep(params) => apply_range_keep(stem, params.start, params.end),
            Self::TypeDelete(params) => apply_type_delete(stem, params),
            Self::ChineseConvert(params) => apply_chinese_convert(stem, params.direction),
            Self::CaseConvert(params) => apply_case_convert(stem, params.mode),
            Self::WidthConvert(params) => apply_width_convert(stem, params.mode),
            Self::PinyinConvert(params) => {
                apply_pinyin_convert(stem, params.format, &params.separator)
            }
            Self::InsertDynamic(params) => {
                apply_insert_dynamic(stem, &params.template, params.position, context)
            }
            Self::ReplaceDynamic(params) => apply_replace_dynamic(stem, &params.template, context),
        }
    }
}

/// 序号值：起始值 + 步长 × 序号，全程饱和运算防溢出
fn serial_value(start: i32, step: i32, index: usize) -> i32 {
    let count = i32::try_from(index).unwrap_or(i32::MAX);
    start.saturating_add(step.saturating_mul(count))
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
    /// 加入顺序：前端维护，恢复原序用，引擎忽略
    #[serde(default)]
    pub added_index: u32,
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
    insert_at(stem, text, position)
}

/// 在指定位置插入文本：按 Unicode 标量切分不断字节
fn insert_at(stem: &str, text: &str, position: i32) -> String {
    let index = resolve_insert_index(stem.chars().count(), position);
    let mut chars = stem.chars();
    let head: String = chars.by_ref().take(index).collect();
    let tail: String = chars.collect();
    format!("{head}{text}{tail}")
}

/// 序号格式化（十进制）：负值钳制为零，最小宽度不足左补零，超出不截断
fn format_serial(value: i32, digits: u32) -> String {
    let width = usize::try_from(digits.max(1)).unwrap_or(usize::MAX);
    let raw = value.max(0).to_string();
    if raw.len() >= width {
        raw
    } else {
        format!("{}{raw}", "0".repeat(width - raw.len()))
    }
}

/// 字母序号：Excel 式双射 26 进制（1→A … 26→Z，27→AA）；小于 1 按 1 处理
fn to_alpha(value: i32, upper: bool) -> String {
    let mut rest = u32::try_from(value.max(1)).unwrap_or(u32::MAX);
    let base = if upper { b'A' } else { b'a' };
    let mut out = Vec::new();
    while rest > 0 {
        rest -= 1;
        let digit = u8::try_from(rest % 26).unwrap_or(0);
        out.push((base + digit) as char);
        rest /= 26;
    }
    out.iter().rev().collect()
}

/// 罗马数字：标准查表，上限 3999，超出回落十进制
fn to_roman(value: i32, upper: bool) -> String {
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut rest = u32::try_from(value).unwrap_or(u32::MAX);
    if !(1..=3999).contains(&rest) {
        return format_serial(value, 1);
    }
    let mut out = String::new();
    for (amount, numeral) in TABLE {
        while rest >= amount {
            out.push_str(numeral);
            rest -= amount;
        }
    }
    if upper { out } else { out.to_lowercase() }
}

/// 格式化序号文本：依次替换 `#N`（十进制，唯一走补零）、`#A` / `#a`（字母）、`#R` / `#r`（罗马数字）；
/// 未知占位符原样保留
fn render_serial(format: &str, value: i32, digits: u32) -> String {
    let mut out = format.replace("#N", &format_serial(value, digits));
    if out.contains("#A") || out.contains("#a") || out.contains("#R") || out.contains("#r") {
        let clamped = value.max(1);
        out = out.replace("#A", &to_alpha(clamped, true));
        out = out.replace("#a", &to_alpha(clamped, false));
        out = out.replace("#R", &to_roman(clamped, true));
        out = out.replace("#r", &to_roman(clamped, false));
    }
    out
}

/// 插入序号：空格式串原样返回，格式化后按位置插入
fn apply_serial(stem: &str, format: &str, value: i32, digits: u32, position: i32) -> String {
    if format.is_empty() {
        return stem.to_owned();
    }
    insert_at(stem, &render_serial(format, value, digits), position)
}

/// 替换为序号：整名替换为格式化序号，空格式串原样返回
fn apply_serial_replace(stem: &str, format: &str, value: i32, digits: u32) -> String {
    if format.is_empty() {
        return stem.to_owned();
    }
    render_serial(format, value, digits)
}

/// 序号补齐：规范目标数字串的宽度，不改变数字本身；无数字串原样返回
fn apply_serial_pad(stem: &str, target: SerialPadTarget, digits: u32) -> String {
    let width = usize::try_from(digits.max(1)).unwrap_or(usize::MAX);
    // 按 Unicode 标量定位数字串起止（字节索引安全）
    let mut start_byte: Option<usize> = None;
    let mut end_byte: usize = 0;
    let mut digit_len = 0;
    match target {
        SerialPadTarget::Trailing => {
            for (index, ch) in stem.char_indices().rev() {
                if !ch.is_ascii_digit() {
                    break;
                }
                start_byte = Some(index);
                end_byte = index + ch.len_utf8();
                digit_len += 1;
            }
        }
        SerialPadTarget::Leading => {
            let mut started = false;
            for (index, ch) in stem.char_indices() {
                if !ch.is_ascii_digit() {
                    if started {
                        break;
                    }
                    continue;
                }
                if !started {
                    start_byte = Some(index);
                    started = true;
                }
                end_byte = index + ch.len_utf8();
                digit_len += 1;
            }
        }
    }
    let Some(start) = start_byte else {
        return stem.to_owned();
    };
    if digit_len >= width {
        return stem.to_owned();
    }
    let mut out = String::with_capacity(stem.len() + width - digit_len);
    out.push_str(&stem[..start]);
    out.push_str(&"0".repeat(width - digit_len));
    out.push_str(&stem[start..end_byte]);
    out.push_str(&stem[end_byte..]);
    out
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

/// 查找删除：查到即删，空内容或非法正则时原样返回
fn apply_find_delete(stem: &str, mode: FindDeleteMode, content: &str, match_case: bool) -> String {
    apply_replace(stem, content, "", mode == FindDeleteMode::Regex, match_case)
}

/// 区间端点解析：复用插入坐标（0 表示开头，-1 表示结尾），超界贴靠两端
fn resolve_range_index(len: usize, position: i32) -> usize {
    resolve_insert_index(len, position)
}

/// 按 Unicode 标量取子串 `[start, end)`：调用方保证端点已贴靠且有序
fn slice_chars(stem: &str, start: usize, end: usize) -> String {
    stem.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

/// 区间删除：起止相等原样返回；小于删 `[s, e)`；大于删两端保留中间，均保原序
fn apply_range_delete(stem: &str, start: i32, end: i32) -> String {
    let len = stem.chars().count();
    let from = resolve_range_index(len, start);
    let to = resolve_range_index(len, end);
    if from == to {
        return stem.to_owned();
    }
    if from < to {
        format!(
            "{}{}",
            slice_chars(stem, 0, from),
            slice_chars(stem, to, len)
        )
    } else {
        slice_chars(stem, to, from)
    }
}

/// 区间裁剪：起止相等返回空串；小于留 `[s, e)`；大于留两端 `[0, e) + [s, len)`，均保原序
fn apply_range_keep(stem: &str, start: i32, end: i32) -> String {
    let len = stem.chars().count();
    let from = resolve_range_index(len, start);
    let to = resolve_range_index(len, end);
    if from == to {
        return String::new();
    }
    if from < to {
        slice_chars(stem, from, to)
    } else {
        format!(
            "{}{}",
            slice_chars(stem, 0, to),
            slice_chars(stem, from, len)
        )
    }
}

/// 是否中文汉字：CJK 主块 + 扩展 A（v1 范围）
const fn is_chinese(value: char) -> bool {
    matches!(value, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}')
}

/// 类型删除：勾选类别即删，全假原样返回；符号为补集（非字母数字、非空白、非中文）；剩余字符保原序
fn apply_type_delete(stem: &str, params: &TypeDeleteParams) -> String {
    if !(params.digits || params.letters || params.whitespace || params.symbols || params.chinese) {
        return stem.to_owned();
    }
    stem.chars()
        .filter(|value| {
            let remove = (params.digits && value.is_ascii_digit())
                || (params.letters && value.is_ascii_alphabetic())
                || (params.whitespace && value.is_whitespace())
                || (params.chinese && is_chinese(*value))
                || (params.symbols
                    && !(value.is_ascii_alphanumeric()
                        || value.is_whitespace()
                        || is_chinese(*value)));
            !remove
        })
        .collect()
}

/// 简繁转换器缓存：词库加载只跑一次，创建失败时回落原样返回
static S2T_CONVERTER: OnceLock<Option<OpenCC>> = OnceLock::new();
static T2S_CONVERTER: OnceLock<Option<OpenCC>> = OnceLock::new();

/// 简繁转换：短语级转换，非中文原样透传
fn apply_chinese_convert(stem: &str, direction: ChineseDirection) -> String {
    let (slot, config) = match direction {
        ChineseDirection::ToTraditional => (&S2T_CONVERTER, BuiltinConfig::S2t),
        ChineseDirection::ToSimplified => (&T2S_CONVERTER, BuiltinConfig::T2s),
    };
    slot.get_or_init(|| OpenCC::from_config(config).ok())
        .as_ref()
        .map_or_else(|| stem.to_owned(), |converter| converter.convert(stem))
}

/// 首字符大写：首字符转大写，其余原样保留
fn capitalize_first(value: &str) -> String {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_uppercase().collect::<String>() + chars.as_str()
}

/// 大小写转换：首字母与词首字母模式只动目标字母，其余保留原样
fn apply_case_convert(stem: &str, mode: CaseMode) -> String {
    match mode {
        CaseMode::Upper => stem.to_uppercase(),
        CaseMode::Lower => stem.to_lowercase(),
        CaseMode::Toggle => {
            let mut out = String::with_capacity(stem.len());
            for value in stem.chars() {
                if value.is_lowercase() {
                    out.extend(value.to_uppercase());
                } else if value.is_uppercase() {
                    out.extend(value.to_lowercase());
                } else {
                    out.push(value);
                }
            }
            out
        }
        CaseMode::Capitalize => capitalize_first(stem),
        CaseMode::Title => {
            let mut out = String::with_capacity(stem.len());
            let mut word_start = true;
            for value in stem.chars() {
                if value.is_whitespace() {
                    out.push(value);
                    word_start = true;
                } else if word_start {
                    out.extend(value.to_uppercase());
                    word_start = false;
                } else {
                    out.push(value);
                }
            }
            out
        }
    }
}

/// 转半角：全角可打印区与 U+3000 映射回半角，其余透传
const fn to_half_width(value: char) -> char {
    if value == '\u{3000}' {
        return ' ';
    }
    if !matches!(value, '\u{FF01}'..='\u{FF5E}') {
        return value;
    }
    match char::from_u32(value as u32 - 0xFEE0) {
        Some(half) => half,
        None => value,
    }
}

/// 转全角：半角可打印区与空格映射为全角，其余透传
const fn to_full_width(value: char) -> char {
    if value == ' ' {
        return '\u{3000}';
    }
    if !matches!(value, '\u{0021}'..='\u{007E}') {
        return value;
    }
    match char::from_u32(value as u32 + 0xFEE0) {
        Some(full) => full,
        None => value,
    }
}

/// 全角半角转换：逐字映射，保原序
fn apply_width_convert(stem: &str, mode: WidthMode) -> String {
    stem.chars()
        .map(|value| match mode {
            WidthMode::ToHalf => to_half_width(value),
            WidthMode::ToFull => to_full_width(value),
        })
        .collect()
}

/// 单字拼音格式化：整体首字母大写在整串组装后另行处理
fn format_pinyin_syllable(plain: &str, format: PinyinFormat) -> String {
    match format {
        PinyinFormat::Lower | PinyinFormat::First => plain.to_owned(),
        PinyinFormat::Upper => plain.to_uppercase(),
        PinyinFormat::Each => capitalize_first(plain),
    }
}

/// 中文拼音转换：无声调全拼，多音字取默认读音，非中文原样透传；
/// 分隔符只垫在相邻两字拼音之间
fn apply_pinyin_convert(stem: &str, format: PinyinFormat, separator: &str) -> String {
    let mut out = String::new();
    let mut prev_was_pinyin = false;
    for value in stem.chars() {
        let Some(syllable) = value.to_pinyin() else {
            out.push(value);
            prev_was_pinyin = false;
            continue;
        };
        if prev_was_pinyin && !separator.is_empty() {
            out.push_str(separator);
        }
        out.push_str(&format_pinyin_syllable(syllable.plain(), format));
        prev_was_pinyin = true;
    }
    if format == PinyinFormat::First {
        capitalize_first(&out)
    } else {
        out
    }
}

/// 文件系统快照：动态模板 `{mtime}` / `{size}` 的数据源；采集失败时整体缺席，占位符渲染为空
struct FsMeta {
    /// 修改时间（本地时区，文件系统不支持时缺席）
    mtime: Option<DateTime<Local>>,
    /// 文件大小（字节）
    size: u64,
}

/// 采集文件系统快照：跟随符号链接，失败回落 `None`（调用方渲染为空并继续）
fn snapshot_fs_meta(path: &std::path::Path) -> Option<FsMeta> {
    let meta = std::fs::metadata(path).ok()?;
    Some(FsMeta {
        mtime: meta.modified().ok().map(DateTime::<Local>::from),
        size: meta.len(),
    })
}

/// 父目录名：取路径最后一段，目录为空、根目录或非 UTF-8 时返回空串
fn parent_dir_name(dir: &str) -> &str {
    if dir.is_empty() {
        return "";
    }
    std::path::Path::new(dir)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
}

/// 大小格式化：缺省字节数，`auto` 按 B/KB/MB/GB 自适应（1024 进制向下取整），`kb/mb/gb` 固定单位；未知单位返回 `None`
fn format_size(size: u64, arg: Option<&str>) -> Option<String> {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * 1024 * 1024;
    match arg {
        None => Some(size.to_string()),
        Some("auto") => {
            if size >= GB {
                Some(format!("{}GB", size / GB))
            } else if size >= MB {
                Some(format!("{}MB", size / MB))
            } else if size >= KB {
                Some(format!("{}KB", size / KB))
            } else {
                Some(format!("{size}B"))
            }
        }
        Some("kb") => Some(format!("{}KB", size / KB)),
        Some("mb") => Some(format!("{}MB", size / MB)),
        Some("gb") => Some(format!("{}GB", size / GB)),
        Some(_) => None,
    }
}

/// 单个占位符渲染：`{now[:格式]}` / `{mtime[:格式]}` / `{size[:单位]}` / `{ext}` / `{parent}`；
/// 未知名、空参数或非法结构返回 `None`（调用方标无效并跳过本条），元数据缺席渲染为空串
fn render_placeholder(
    token: &str,
    now: &DateTime<Local>,
    fs: Option<&FsMeta>,
    ext: &str,
    parent: &str,
) -> Option<String> {
    const DEFAULT_TIME_FORMAT: &str = "%Y%m%d_%H%M%S";
    let (name, arg) = match token.split_once(':') {
        Some((name, arg)) => (name, Some(arg)),
        None => (token, None),
    };
    match name {
        "now" => {
            let format = arg.unwrap_or(DEFAULT_TIME_FORMAT);
            if format.is_empty() {
                return None;
            }
            Some(now.format(format).to_string())
        }
        "mtime" => {
            let format = arg.unwrap_or(DEFAULT_TIME_FORMAT);
            if format.is_empty() {
                return None;
            }
            Some(
                fs.and_then(|meta| meta.mtime.as_ref())
                    .map_or_else(String::new, |time| time.format(format).to_string()),
            )
        }
        "size" => fs.map_or_else(|| Some(String::new()), |meta| format_size(meta.size, arg)),
        "ext" => {
            if arg.is_some() {
                return None;
            }
            Some(ext.to_owned())
        }
        "parent" => {
            if arg.is_some() {
                return None;
            }
            Some(parent.to_owned())
        }
        _ => None,
    }
}

/// 动态模板渲染：`{token}` / `{token:参数}` 占位符，`{{` / `}}` 转义为字面量；
/// 未闭合括号、孤立 `}` 或未知占位符返回 `None`
fn render_dynamic_template(
    template: &str,
    now: &DateTime<Local>,
    fs: Option<&FsMeta>,
    ext: &str,
    parent: &str,
) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                out.push('{');
                continue;
            }
            let mut token = String::new();
            let mut closed = false;
            for inner in chars.by_ref() {
                if inner == '}' {
                    closed = true;
                    break;
                }
                token.push(inner);
            }
            if !closed {
                return None;
            }
            let value = render_placeholder(&token, now, fs, ext, parent)?;
            out.push_str(&value);
        } else if ch == '}' {
            if chars.peek() == Some(&'}') {
                chars.next();
                out.push('}');
            } else {
                return None;
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

/// 插入动态值：空模板原样返回；渲染失败原样返回（可用性由 validity 另行标出）
fn apply_insert_dynamic(
    stem: &str,
    template: &str,
    position: i32,
    context: &RuleApplyContext,
) -> String {
    if template.is_empty() {
        return stem.to_owned();
    }
    let Some(rendered) = render_dynamic_template(
        template,
        context.now,
        context.fs.as_ref(),
        context.ext,
        context.parent,
    ) else {
        return stem.to_owned();
    };
    insert_at(stem, &rendered, position)
}

/// 替换为动态值：整名替换为渲染结果；空模板或渲染失败原样返回
fn apply_replace_dynamic(stem: &str, template: &str, context: &RuleApplyContext) -> String {
    if template.is_empty() {
        return stem.to_owned();
    }
    render_dynamic_template(
        template,
        context.now,
        context.fs.as_ref(),
        context.ext,
        context.parent,
    )
    .unwrap_or_else(|| stem.to_owned())
}

/// 模板结构校验：空模板恒有效（跳过语义）；否则以固定采样试渲染，未知占位符或括号失衡即无效
fn is_template_valid(template: &str) -> bool {
    if template.is_empty() {
        return true;
    }
    let sample = DateTime::<Local>::from(std::time::UNIX_EPOCH);
    let fs = FsMeta {
        mtime: None,
        size: 0,
    };
    render_dynamic_template(template, &sample, Some(&fs), "", "").is_some()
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
/// 普通查找的字面串恒合法，添加前后缀、插入字符、区间、类型删除与字符转换恒可用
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
        RenameRule::SerialNumber(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::SerialReplace(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::SerialPad(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::FindDelete(params) => {
            let valid = match params.mode {
                FindDeleteMode::Text => true,
                FindDeleteMode::Regex => {
                    params.content.is_empty() || is_regex_valid(&params.content)
                }
            };
            RuleValidity {
                id: params.id.clone(),
                valid,
                unsupported_replacement: false,
            }
        }
        RenameRule::RangeDelete(params) | RenameRule::RangeKeep(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::TypeDelete(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::ChineseConvert(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::CaseConvert(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::WidthConvert(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::PinyinConvert(params) => RuleValidity {
            id: params.id.clone(),
            valid: true,
            unsupported_replacement: false,
        },
        RenameRule::InsertDynamic(params) => RuleValidity {
            id: params.id.clone(),
            valid: is_template_valid(&params.template),
            unsupported_replacement: false,
        },
        RenameRule::ReplaceDynamic(params) => RuleValidity {
            id: params.id.clone(),
            valid: is_template_valid(&params.template),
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
    let dynamic_active = enabled.iter().any(|rule| {
        matches!(
            rule,
            RenameRule::InsertDynamic(_) | RenameRule::ReplaceDynamic(_)
        )
    });
    // 同批次统一当前时间：同批文件的 `{now}` 保持一致
    let now = Local::now();
    let mut stems: Vec<String> = Vec::with_capacity(files.len());
    let mut previews: Vec<String> = Vec::with_capacity(files.len());
    for (file_index, file) in files.iter().enumerate() {
        let (stem, ext) = split_stem_ext(&file.name);
        let fs = if dynamic_active {
            snapshot_fs_meta(&source_path(file))
        } else {
            None
        };
        let context = RuleApplyContext {
            index: file_index,
            now: &now,
            fs,
            ext: ext.strip_prefix('.').unwrap_or(""),
            parent: parent_dir_name(&file.dir),
        };
        let next = enabled.iter().fold(stem.to_owned(), |current, rule| {
            rule.apply(&current, &context)
        });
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
            added_index: 0,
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

    /// 序号规则构造
    fn serial(
        id: &str,
        format: &str,
        start: i32,
        step: i32,
        digits: u32,
        position: i32,
    ) -> RenameRule {
        RenameRule::SerialNumber(SerialParams {
            id: id.to_owned(),
            enabled: true,
            format: format.to_owned(),
            start,
            step,
            digits,
            position,
        })
    }

    #[test]
    fn serial_numbers_follow_list_order() {
        let files = vec![file("1", "b.txt"), file("2", "a.txt"), file("3", "c.txt")];
        let rows = preview_names(&files, &[serial("s", "#N", 1, 1, 3, 0)]);
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["001b.txt", "002a.txt", "003c.txt"]);
    }

    #[test]
    fn serial_supports_custom_format_and_position() {
        // 后缀位置 + 自定义格式
        let rows = preview_names(&[file("1", "a.txt")], &[serial("s", "No.#N", 1, 1, 2, -1)]);
        assert_eq!(rows.rows[0].preview, "aNo.01.txt");
        // 无占位符的格式串按常量插入
        let rows = preview_names(&[file("1", "a.txt")], &[serial("s", "v", 1, 1, 2, 0)]);
        assert_eq!(rows.rows[0].preview, "va.txt");
        // 空格式串整条跳过
        let rows = preview_names(&[file("1", "a.txt")], &[serial("s", "", 1, 1, 2, 0)]);
        assert_eq!(rows.rows[0].preview, "a.txt");
    }

    #[test]
    fn serial_step_and_start_cover_negative_and_zero() {
        // 负步长倒数
        let rows = preview_names(
            &[file("1", "a.txt"), file("2", "b.txt"), file("3", "c.txt")],
            &[serial("s", "#N", 3, -1, 2, 0)],
        );
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["03a.txt", "02b.txt", "01c.txt"]);
        // 步长为零时序号相同（由重名冲突标出，不在此断言）
        let rows = preview_names(
            &[file("1", "a.txt"), file("2", "b.txt")],
            &[serial("s", "#N", 5, 0, 2, 0)],
        );
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["05a.txt", "05b.txt"]);
    }

    #[test]
    fn serial_digits_pad_but_never_truncate() {
        // 超出位宽不截断
        let rows = preview_names(&[file("1", "a.txt")], &[serial("s", "#N", 100, 1, 2, 0)]);
        assert_eq!(rows.rows[0].preview, "100a.txt");
    }

    #[test]
    fn serial_counts_unicode_scalars_like_insert() {
        let rows = preview_names(&[file("1", "文件.txt")], &[serial("s", "[#N]", 1, 1, 1, 1)]);
        assert_eq!(rows.rows[0].preview, "文[1]件.txt");
    }

    /// 查找删除规则构造
    fn find_delete(id: &str, mode: FindDeleteMode, content: &str, match_case: bool) -> RenameRule {
        RenameRule::FindDelete(FindDeleteParams {
            id: id.to_owned(),
            enabled: true,
            mode,
            content: content.to_owned(),
            match_case,
        })
    }

    /// 区间删除规则构造
    fn range_delete(id: &str, start: i32, end: i32) -> RenameRule {
        RenameRule::RangeDelete(RangeParams {
            id: id.to_owned(),
            enabled: true,
            start,
            end,
        })
    }

    /// 区间裁剪规则构造
    fn range_keep(id: &str, start: i32, end: i32) -> RenameRule {
        RenameRule::RangeKeep(RangeParams {
            id: id.to_owned(),
            enabled: true,
            start,
            end,
        })
    }

    /// 类型删除规则构造
    #[allow(clippy::fn_params_excessive_bools)]
    fn type_delete(
        id: &str,
        digits: bool,
        letters: bool,
        whitespace: bool,
        symbols: bool,
        chinese: bool,
    ) -> RenameRule {
        RenameRule::TypeDelete(TypeDeleteParams {
            id: id.to_owned(),
            enabled: true,
            digits,
            letters,
            whitespace,
            symbols,
            chinese,
        })
    }

    #[test]
    fn find_delete_removes_text_matches() {
        assert_eq!(
            previews(
                &[file("1", "abcabc.jpg")],
                &[find_delete("r", FindDeleteMode::Text, "bc", false)]
            ),
            vec!["aa.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "img_01.jpg")],
                &[find_delete("r", FindDeleteMode::Text, "IMG", false)]
            ),
            vec!["_01.jpg".to_owned()]
        );
    }

    #[test]
    fn find_delete_respects_match_case() {
        assert_eq!(
            previews(
                &[file("1", "img_01.jpg")],
                &[find_delete("r", FindDeleteMode::Text, "IMG", true)]
            ),
            vec!["img_01.jpg".to_owned()]
        );
    }

    #[test]
    fn find_delete_supports_regex_and_flags_invalid() {
        assert_eq!(
            previews(
                &[file("1", "img01.jpg")],
                &[find_delete("r", FindDeleteMode::Regex, "\\d+", false)]
            ),
            vec!["img.jpg".to_owned()]
        );
        let report = preview_names(
            &[file("1", "img01.jpg")],
            &[find_delete("r", FindDeleteMode::Regex, "([)", false)],
        );
        assert_eq!(report.rows[0].preview, "img01.jpg");
        assert!(!report.rule_validity[0].valid);
        assert_eq!(
            previews(
                &[file("1", "a.jpg")],
                &[find_delete("r", FindDeleteMode::Text, "", false)]
            ),
            vec!["a.jpg".to_owned()]
        );
    }

    #[test]
    fn range_delete_covers_forward_wrap_and_noop() {
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_delete("r", 1, 3)]),
            vec!["ade.jpg".to_owned()]
        );
        // 起止相等原样返回
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_delete("r", 1, 1)]),
            vec!["abcde.jpg".to_owned()]
        );
        // 起点大于终点删两端保留中间：(-2, 1) 删 a 与 e
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_delete("r", -2, 1)]),
            vec!["bcd.jpg".to_owned()]
        );
        // 超界贴靠后再判
        assert_eq!(
            previews(&[file("1", "abc.jpg")], &[range_delete("r", -99, 99)]),
            vec![".jpg".to_owned()]
        );
        // 按 Unicode 标量计数不断字节
        assert_eq!(
            previews(&[file("1", "文件名.txt")], &[range_delete("r", 1, 2)]),
            vec!["文名.txt".to_owned()]
        );
    }

    #[test]
    fn range_keep_keeps_forward_wrap_and_empty_on_equal() {
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_keep("r", 1, 3)]),
            vec!["bc.jpg".to_owned()]
        );
        // wrap 按原序拼接两端
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_keep("r", -2, 1)]),
            vec!["ae.jpg".to_owned()]
        );
        // 裁剪默认 (0, -1) 保留全部
        assert_eq!(
            previews(&[file("1", "abcde.jpg")], &[range_keep("r", 0, -1)]),
            vec!["abcde.jpg".to_owned()]
        );
    }

    #[test]
    fn range_keep_equal_returns_empty_and_conflicts() {
        let report = preview_names(&[file("1", "abcde.jpg")], &[range_keep("r", 1, 1)]);
        assert_eq!(report.rows[0].preview, ".jpg");
        assert!(report.rows[0].conflicts.contains(&NameConflict::Empty));
    }

    #[test]
    fn type_delete_removes_selected_categories() {
        assert_eq!(
            previews(
                &[file("1", "img_01.jpg")],
                &[type_delete("r", true, false, false, false, false)]
            ),
            vec!["img_.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "a b-c.jpg")],
                &[type_delete("r", false, false, true, true, false)]
            ),
            vec!["abc.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "文件A1.jpg")],
                &[type_delete("r", false, false, false, false, true)]
            ),
            vec!["A1.jpg".to_owned()]
        );
        // 五项全假原样返回
        assert_eq!(
            previews(
                &[file("1", "a1.jpg")],
                &[type_delete("r", false, false, false, false, false)]
            ),
            vec!["a1.jpg".to_owned()]
        );
    }

    /// 简繁转换规则构造
    fn chinese(id: &str, direction: ChineseDirection) -> RenameRule {
        RenameRule::ChineseConvert(ChineseConvertParams {
            id: id.to_owned(),
            enabled: true,
            direction,
        })
    }

    /// 大小写转换规则构造
    fn case(id: &str, mode: CaseMode) -> RenameRule {
        RenameRule::CaseConvert(CaseConvertParams {
            id: id.to_owned(),
            enabled: true,
            mode,
        })
    }

    /// 全角半角转换规则构造
    fn width(id: &str, mode: WidthMode) -> RenameRule {
        RenameRule::WidthConvert(WidthConvertParams {
            id: id.to_owned(),
            enabled: true,
            mode,
        })
    }

    /// 拼音转换规则构造
    fn pinyin_convert(id: &str, format: PinyinFormat, separator: &str) -> RenameRule {
        RenameRule::PinyinConvert(PinyinParams {
            id: id.to_owned(),
            enabled: true,
            format,
            separator: separator.to_owned(),
        })
    }

    #[test]
    fn chinese_convert_covers_both_directions() {
        assert_eq!(
            previews(
                &[file("1", "开放中文转换.jpg")],
                &[chinese("r", ChineseDirection::ToTraditional)]
            ),
            vec!["開放中文轉換.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "開放中文轉換.jpg")],
                &[chinese("r", ChineseDirection::ToSimplified)]
            ),
            vec!["开放中文转换.jpg".to_owned()]
        );
        // 非中文透传
        assert_eq!(
            previews(
                &[file("1", "abc123.jpg")],
                &[chinese("r", ChineseDirection::ToTraditional)]
            ),
            vec!["abc123.jpg".to_owned()]
        );
    }

    #[test]
    fn case_convert_covers_five_modes() {
        assert_eq!(
            previews(&[file("1", "aBc.jpg")], &[case("r", CaseMode::Upper)]),
            vec!["ABC.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "aBc.jpg")], &[case("r", CaseMode::Lower)]),
            vec!["abc.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "aBc文件.jpg")], &[case("r", CaseMode::Toggle)]),
            vec!["AbC文件.jpg".to_owned()]
        );
        // 首字母只动首字母
        assert_eq!(
            previews(&[file("1", "aBC.jpg")], &[case("r", CaseMode::Capitalize)]),
            vec!["ABC.jpg".to_owned()]
        );
        // 词首字母按空白分词并保留分隔符
        assert_eq!(
            previews(
                &[file("1", "hello  world.jpg")],
                &[case("r", CaseMode::Title)]
            ),
            vec!["Hello  World.jpg".to_owned()]
        );
    }

    #[test]
    fn width_convert_round_trips() {
        assert_eq!(
            previews(
                &[file("1", "ＡＢＣ，．　.jpg")],
                &[width("r", WidthMode::ToHalf)]
            ),
            vec!["ABC,. .jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "ABC,. .jpg")], &[width("r", WidthMode::ToFull)]),
            vec!["ＡＢＣ，．　.jpg".to_owned()]
        );
        // 非映射字符透传
        assert_eq!(
            previews(&[file("1", "文件.jpg")], &[width("r", WidthMode::ToHalf)]),
            vec!["文件.jpg".to_owned()]
        );
    }

    #[test]
    fn pinyin_convert_covers_four_formats() {
        assert_eq!(
            previews(
                &[file("1", "拼音.jpg")],
                &[pinyin_convert("r", PinyinFormat::Lower, "")]
            ),
            vec!["pinyin.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "拼音.jpg")],
                &[pinyin_convert("r", PinyinFormat::Upper, "")]
            ),
            vec!["PINYIN.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "拼音.jpg")],
                &[pinyin_convert("r", PinyinFormat::Each, "")]
            ),
            vec!["PinYin.jpg".to_owned()]
        );
        assert_eq!(
            previews(
                &[file("1", "拼音.jpg")],
                &[pinyin_convert("r", PinyinFormat::First, "")]
            ),
            vec!["Pinyin.jpg".to_owned()]
        );
    }

    #[test]
    fn pinyin_convert_joins_adjacent_syllables_only() {
        // 分隔符只垫在相邻拼音之间，非中文直接贴靠
        assert_eq!(
            previews(
                &[file("1", "文件A1.jpg")],
                &[pinyin_convert("r", PinyinFormat::Lower, "-")]
            ),
            vec!["wen-jianA1.jpg".to_owned()]
        );
        // 多音字取默认读音（行默认 xing）
        assert_eq!(
            previews(
                &[file("1", "银行.jpg")],
                &[pinyin_convert("r", PinyinFormat::Lower, "")]
            ),
            vec!["yinxing.jpg".to_owned()]
        );
    }

    #[test]
    fn text_convert_rules_are_always_valid() {
        let report = preview_names(
            &[file("1", "a文件.jpg")],
            &[
                chinese("r", ChineseDirection::ToTraditional),
                case("r", CaseMode::Lower),
                width("r", WidthMode::ToHalf),
                pinyin_convert("r", PinyinFormat::Lower, "-"),
            ],
        );
        assert!(report.rule_validity.iter().all(|item| item.valid));
    }

    #[test]
    fn serial_composes_with_replace() {
        let rows = previews(
            &[file("1", "a.jpg"), file("2", "b.jpg")],
            &[plain("r", "a", "A", false), serial("s", "#N-", 1, 1, 1, 0)],
        );
        assert_eq!(rows, vec!["1-A.jpg", "2-b.jpg"]);
    }

    #[test]
    fn serial_is_always_valid() {
        let report = preview_names(&[file("1", "a.jpg")], &[serial("s", "#N", 0, 1, 1, 0)]);
        assert!(report.rule_validity.iter().all(|item| item.valid));
    }

    /// 替换为序号规则构造
    fn serial_replace(id: &str, format: &str, start: i32, step: i32, digits: u32) -> RenameRule {
        RenameRule::SerialReplace(SerialReplaceParams {
            id: id.to_owned(),
            enabled: true,
            format: format.to_owned(),
            start,
            step,
            digits,
        })
    }

    /// 序号补齐规则构造
    fn serial_pad(id: &str, target: SerialPadTarget, digits: u32) -> RenameRule {
        RenameRule::SerialPad(SerialPadParams {
            id: id.to_owned(),
            enabled: true,
            target,
            digits,
        })
    }

    #[test]
    fn serial_replace_replaces_whole_stem() {
        let rows = preview_names(
            &[file("1", "a.txt"), file("2", "bb.txt")],
            &[serial_replace("s", "IMG_#N", 1, 1, 3)],
        );
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["IMG_001.txt", "IMG_002.txt"]);
    }

    #[test]
    fn serial_replace_empty_format_is_noop() {
        let rows = preview_names(&[file("1", "a.txt")], &[serial_replace("s", "", 1, 1, 3)]);
        assert_eq!(rows.rows[0].preview, "a.txt");
    }

    #[test]
    fn serial_format_supports_alpha_and_roman_placeholders() {
        let rows = preview_names(
            &[file("1", "a.txt"), file("2", "b.txt"), file("3", "c.txt")],
            &[serial_replace("s", "#A-#a-#R-#r", 1, 1, 1)],
        );
        assert_eq!(rows.rows[0].preview, "A-a-I-i.txt");
        // 27 → AA（Excel 式进位），-1 按 1 处理
        let rows = preview_names(
            &[file("1", "a.txt")],
            &[serial_replace("s", "#A", 27, 0, 1)],
        );
        assert_eq!(rows.rows[0].preview, "AA.txt");
        let rows = preview_names(&[file("1", "a.txt")], &[serial_replace("s", "#R", 0, 1, 1)]);
        assert_eq!(rows.rows[0].preview, "I.txt");
    }

    #[test]
    fn serial_roman_falls_back_to_decimal_beyond_limit() {
        let rows = preview_names(
            &[file("1", "a.txt")],
            &[serial_replace("s", "#R", 4000, 0, 1)],
        );
        assert_eq!(rows.rows[0].preview, "4000.txt");
        let rows = preview_names(&[file("1", "a.txt")], &[serial_replace("s", "#R", 4, 0, 1)]);
        assert_eq!(rows.rows[0].preview, "IV.txt");
    }

    #[test]
    fn serial_unknown_placeholders_stay_literal() {
        let rows = preview_names(
            &[file("1", "a.txt")],
            &[serial_replace("s", "v$N", 1, 1, 1)],
        );
        assert_eq!(rows.rows[0].preview, "v$N.txt");
    }

    #[test]
    fn serial_pad_normalizes_trailing_digits() {
        let rows = preview_names(
            &[file("1", "img1.jpg"), file("2", "img10.jpg")],
            &[serial_pad("p", SerialPadTarget::Trailing, 2)],
        );
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["img01.jpg", "img10.jpg"]);
    }

    #[test]
    fn serial_pad_supports_leading_digits_and_skips_plain_names() {
        let rows = preview_names(
            &[file("1", "01-img.jpg"), file("2", "img.jpg")],
            &[serial_pad("p", SerialPadTarget::Leading, 3)],
        );
        let previews: Vec<&str> = rows.rows.iter().map(|row| row.preview.as_str()).collect();
        assert_eq!(previews, vec!["001-img.jpg", "img.jpg"]);
    }

    #[test]
    fn serial_replace_and_pad_are_always_valid() {
        let report = preview_names(
            &[file("1", "a1.txt")],
            &[
                serial_replace("s", "#N", 0, 1, 1),
                serial_pad("p", SerialPadTarget::Trailing, 2),
            ],
        );
        assert!(report.rule_validity.iter().all(|item| item.valid));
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
            added_index: 0,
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

    /// 插入动态值规则构造
    fn insert_dynamic(id: &str, template: &str, position: i32) -> RenameRule {
        RenameRule::InsertDynamic(InsertDynamicParams {
            id: id.to_owned(),
            enabled: true,
            template: template.to_owned(),
            position,
        })
    }

    /// 替换为动态值规则构造
    fn replace_dynamic(id: &str, template: &str) -> RenameRule {
        RenameRule::ReplaceDynamic(ReplaceDynamicParams {
            id: id.to_owned(),
            enabled: true,
            template: template.to_owned(),
        })
    }

    /// 固定采样时间：与机器时区无关
    fn sample_time() -> DateTime<Local> {
        use chrono::TimeZone as _;
        Local
            .with_ymd_and_hms(2026, 3, 5, 9, 4, 7)
            .single()
            .unwrap()
    }

    #[test]
    fn dynamic_contract_shape_uses_kebab_case_tags() {
        let value: Value = serde_json::to_value(insert_dynamic("r", "{now}", -1)).unwrap();
        assert_eq!(value["type"], Value::String("insert-dynamic".to_owned()));
        assert_eq!(value["template"], Value::String("{now}".to_owned()));
        let value: Value = serde_json::to_value(replace_dynamic("r", "{size}")).unwrap();
        assert_eq!(value["type"], Value::String("replace-dynamic".to_owned()));
    }

    #[test]
    fn dynamic_now_renders_strftime_samples() {
        let sample = sample_time();
        assert_eq!(
            render_dynamic_template("{now:%Y%m%d_%H%M%S}", &sample, None, "", ""),
            Some("20260305_090407".to_owned())
        );
        assert_eq!(
            render_dynamic_template("v{now:%Y}!", &sample, None, "", ""),
            Some("v2026!".to_owned())
        );
        // 缺省格式为紧凑安全形
        assert_eq!(
            render_dynamic_template("{now}", &sample, None, "", ""),
            Some("20260305_090407".to_owned())
        );
    }

    #[test]
    fn dynamic_escape_renders_braces_literally() {
        let sample = sample_time();
        assert_eq!(
            render_dynamic_template("v{{now}}x", &sample, None, "", ""),
            Some("v{now}x".to_owned())
        );
        assert_eq!(
            render_dynamic_template("100}}{ext}", &sample, None, "jpg", ""),
            Some("100}jpg".to_owned())
        );
    }

    #[test]
    fn dynamic_invalid_templates_are_skipped_and_flagged() {
        for template in [
            "{unknown}",
            "{now",
            "a}b",
            "{}",
            "{ size}",
            "{size:xx}",
            "{ext:x}",
            "{parent:y}",
            "{now:}",
            "{size:}",
        ] {
            let report = preview_names(&[file("1", "a.jpg")], &[insert_dynamic("r", template, -1)]);
            assert_eq!(report.rows[0].preview, "a.jpg", "模板：{template}");
            assert!(!report.rule_validity[0].valid, "模板：{template}");
        }
    }

    #[test]
    fn dynamic_empty_template_is_noop_and_valid() {
        let report = preview_names(
            &[file("1", "a.jpg")],
            &[insert_dynamic("d", "", 0), replace_dynamic("e", "")],
        );
        assert_eq!(report.rows[0].preview, "a.jpg");
        assert!(report.rule_validity.iter().all(|item| item.valid));
    }

    #[test]
    fn dynamic_size_units_round_down() {
        assert_eq!(format_size(4, None), Some("4".to_owned()));
        assert_eq!(format_size(4, Some("auto")), Some("4B".to_owned()));
        assert_eq!(format_size(1500, Some("auto")), Some("1KB".to_owned()));
        assert_eq!(format_size(2048, Some("kb")), Some("2KB".to_owned()));
        assert_eq!(
            format_size(3 * 1024 * 1024, Some("mb")),
            Some("3MB".to_owned())
        );
        assert_eq!(
            format_size(2 * 1024 * 1024 * 1024, Some("gb")),
            Some("2GB".to_owned())
        );
        assert_eq!(format_size(1, Some("xx")), None);
    }

    #[test]
    #[allow(clippy::literal_string_with_formatting_args)]
    fn dynamic_size_ext_parent_render_from_real_files() {
        let dir = sandbox(&["doc.txt"]);
        std::fs::write(dir.join("big.bin"), vec![0u8; 2048]).unwrap();
        let parent = dir.file_name().unwrap().to_str().unwrap().to_owned();
        let files = vec![
            sandbox_file(&dir, "1", "doc.txt"),
            sandbox_file(&dir, "2", "big.bin"),
        ];
        let rows = previews(
            &files,
            &[insert_dynamic(
                "d",
                "[{size}|{size:auto}|{ext}|{parent}]",
                0,
            )],
        );
        assert_eq!(
            rows,
            vec![
                format!("[4|4B|txt|{parent}]doc.txt"),
                format!("[2048|2KB|bin|{parent}]big.bin"),
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dynamic_mtime_renders_year_and_missing_falls_back_empty() {
        let dir = sandbox(&["a.txt"]);
        let files = vec![sandbox_file(&dir, "1", "a.txt")];
        let rows = previews(&files, &[replace_dynamic("d", "{mtime:%Y}")]);
        let stem = rows[0].strip_suffix(".txt").unwrap();
        assert_eq!(stem.len(), 4);
        assert!(stem.chars().all(|value| value.is_ascii_digit()));
        // 缺失文件回落空串：整名被替换为空即空名冲突
        let report = preview_names(
            &[file("1", "a.txt")],
            &[replace_dynamic("d", "{mtime}{size}")],
        );
        assert_eq!(report.rows[0].preview, ".txt");
        assert!(report.rows[0].conflicts.contains(&NameConflict::Empty));
        assert!(report.rule_validity[0].valid);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dynamic_illegal_output_is_flagged_as_conflict() {
        // `%H:%M` 渲染出冒号：结构有效，但落盘非法
        let report = preview_names(
            &[file("1", "a.txt")],
            &[insert_dynamic("d", "{now:%H:%M}", -1)],
        );
        assert!(report.rule_validity[0].valid);
        assert!(
            report.rows[0]
                .conflicts
                .contains(&NameConflict::IllegalChars)
        );
    }

    #[test]
    fn dynamic_rules_compose_with_other_rules() {
        assert_eq!(
            previews(
                &[file("1", "a.jpg")],
                &[
                    plain("r", "a", "photo", false),
                    insert_dynamic("d", "-{ext}", -1)
                ]
            ),
            vec!["photo-jpg.jpg".to_owned()]
        );
        assert_eq!(
            previews(&[file("1", "a.jpg")], &[replace_dynamic("d", "{ext}")]),
            vec!["jpg.jpg".to_owned()]
        );
    }
}
