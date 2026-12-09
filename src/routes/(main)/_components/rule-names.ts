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
  }
}

/** 操作分组展示名 */
export function operationGroupName(id: OperationGroup["id"]): string {
  switch (id) {
    case "find-replace":
      return m.rename_group_find_replace();
  }
}
