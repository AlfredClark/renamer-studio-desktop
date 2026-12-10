// 规则类型与分组展示名：渲染期调用 paraglide 取文案，自动跟随语言切换。
import { m } from "#libs/i18n/paraglide/messages";
import type { OperationGroup } from "#libs/rename/operations";
import type { RenameRuleType } from "#libs/rename/types";

/** 规则类型展示名 */
export function ruleTypeName(type: RenameRuleType): string {
  switch (type) {
    case "plain-replace":
      return m.rename_rule_plain_replace();
    case "regex-replace":
      return m.rename_rule_regex_replace();
    case "add-prefix":
      return m.rename_rule_add_prefix();
    case "add-suffix":
      return m.rename_rule_add_suffix();
    case "insert-text":
      return m.rename_rule_insert();
    case "serial-number":
      return m.rename_rule_serial_number();
    case "serial-replace":
      return m.rename_rule_serial_replace();
    case "serial-pad":
      return m.rename_rule_serial_pad();
    case "find-delete":
      return m.rename_rule_find_delete();
    case "range-delete":
      return m.rename_rule_range_delete();
    case "range-keep":
      return m.rename_rule_range_keep();
    case "type-delete":
      return m.rename_rule_type_delete();
    case "chinese-convert":
      return m.rename_rule_chinese_convert();
    case "case-convert":
      return m.rename_rule_case_convert();
    case "width-convert":
      return m.rename_rule_width_convert();
    case "pinyin-convert":
      return m.rename_rule_pinyin_convert();
    case "insert-dynamic":
      return m.rename_rule_insert_dynamic();
    case "replace-dynamic":
      return m.rename_rule_replace_dynamic();
  }
}

/** 操作分组展示名 */
export function operationGroupName(id: OperationGroup["id"]): string {
  switch (id) {
    case "find-replace":
      return m.rename_group_find_replace();
    case "add-text":
      return m.rename_group_add_text();
    case "serial-number":
      return m.rename_group_serial_number();
    case "remove-trim":
      return m.rename_group_remove_trim();
    case "text-convert":
      return m.rename_group_text_convert();
    case "dynamic-value":
      return m.rename_group_dynamic_value();
  }
}
