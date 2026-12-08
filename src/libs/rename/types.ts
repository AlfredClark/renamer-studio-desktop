// 批量重命名领域类型：规则联合类型 + 文件项 + 预览行，供引擎与页面组件共用。
// 所有规则只作用于主名，扩展名保持不变。

/** 规则类型：决定参数结构与引擎分支 */
export type RenameRuleType = "replace" | "case" | "serial" | "affix";

/** 规则公共字段：唯一标识 + 启用开关 */
export interface RuleBase {
  /** 规则唯一标识 */
  id: string;
  /** 是否参与预览 */
  enabled: boolean;
}

/** 查找替换规则：作用于主名 */
export interface ReplaceRule extends RuleBase {
  type: "replace";
  /** 查找文本或正则 */
  find: string;
  /** 替换为 */
  replaceWith: string;
  /** 是否按正则解释查找串 */
  useRegex: boolean;
  /** 是否区分大小写 */
  matchCase: boolean;
}

/** 大小写规则：作用于主名 */
export interface CaseRule extends RuleBase {
  type: "case";
  /** 转换模式 */
  mode: "upper" | "lower" | "capitalize";
}

/** 序号规则：在主名前或后插入序号 */
export interface SerialRule extends RuleBase {
  type: "serial";
  /** 起始值 */
  start: number;
  /** 步长 */
  step: number;
  /** 补零位数 */
  digits: number;
  /** 插入位置 */
  position: "prefix" | "suffix";
  /** 序号与主名的分隔符 */
  separator: string;
}

/** 前缀后缀规则：固定文本 */
export interface AffixRule extends RuleBase {
  type: "affix";
  /** 插入位置 */
  position: "prefix" | "suffix";
  /** 固定文本 */
  text: string;
}

/** 重命名规则联合类型 */
export type RenameRule = ReplaceRule | CaseRule | SerialRule | AffixRule;

/** 待重命名文件：目录与文件名分离存放 */
export interface FileItem {
  /** 列表唯一标识 */
  id: string;
  /** 所在目录 */
  dir: string;
  /** 含扩展名的完整文件名 */
  name: string;
}

/** 预览冲突类型 */
export type NameConflict = "duplicate" | "empty" | "illegal-chars" | "case-only";

/** 预览行：原名、预览名与冲突标记 */
export interface PreviewRow {
  /** 对应文件标识 */
  id: string;
  /** 原文件名 */
  original: string;
  /** 应用规则后的文件名 */
  preview: string;
  /** 冲突标记 */
  conflicts: NameConflict[];
}
