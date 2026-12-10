// 重命名契约类型：唯一真源是后端 `features::rename`，经 specta 生成绑定；
// 本模块只做透出，禁止在此手写业务语义。
import type { RenameRule as GeneratedRule } from "#libs/commands/bindings";

export type {
  AbortReason,
  AffixParams,
  ApplyReport,
  CaseConvertParams,
  CaseMode,
  ChineseConvertParams,
  ChineseDirection,
  ExpectedName,
  FileApplyResult,
  FileItem,
  FileOutcome,
  FindDeleteMode,
  FindDeleteParams,
  FindReplaceParams,
  InsertParams,
  NameConflict,
  PinyinFormat,
  PinyinParams,
  PreviewReport,
  PreviewRow,
  RangeParams,
  RenameRule,
  RuleValidity,
  SerialPadParams,
  SerialPadTarget,
  SerialParams,
  SerialReplaceParams,
  TypeDeleteParams,
  WidthConvertParams,
  WidthMode,
} from "#libs/commands/bindings";

/** 规则类型：决定参数结构与引擎分支 */
export type RenameRuleType = GeneratedRule["type"];
