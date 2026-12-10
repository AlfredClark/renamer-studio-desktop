// 操作分组注册表：添加操作下拉的一级分组与二级操作，后续加分组只追加数组。
import type { RenameRuleType } from "./types";

/** 单个可添加操作：仅承载规则类型，展示名由 rule-names 解析 */
export interface OperationDef {
  /** 对应规则类型 */
  type: RenameRuleType;
}

/** 操作分组：一级菜单项 + 悬停展开的二级操作 */
export interface OperationGroup {
  /** 分组标识，用于展示名映射 */
  id:
    | "find-replace"
    | "add-text"
    | "serial-number"
    | "remove-trim"
    | "text-convert"
    | "dynamic-value";
  /** 组内操作 */
  operations: OperationDef[];
}

/** 操作分组序列 */
export const OPERATION_GROUPS: OperationGroup[] = [
  {
    id: "find-replace",
    operations: [{ type: "plain-replace" }, { type: "regex-replace" }],
  },
  {
    id: "add-text",
    operations: [{ type: "add-prefix" }, { type: "add-suffix" }, { type: "insert-text" }],
  },
  {
    id: "serial-number",
    operations: [{ type: "serial-number" }, { type: "serial-replace" }, { type: "serial-pad" }],
  },
  {
    id: "remove-trim",
    operations: [
      { type: "find-delete" },
      { type: "range-delete" },
      { type: "range-keep" },
      { type: "type-delete" },
    ],
  },
  {
    id: "text-convert",
    operations: [
      { type: "chinese-convert" },
      { type: "case-convert" },
      { type: "width-convert" },
      { type: "pinyin-convert" },
    ],
  },
  {
    id: "dynamic-value",
    operations: [{ type: "insert-dynamic" }, { type: "replace-dynamic" }],
  },
];
