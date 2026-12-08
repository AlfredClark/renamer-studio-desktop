// 规则类型名：渲染期调用 paraglide 取文案，自动跟随语言切换。
import { m } from "#libs/i18n/paraglide/messages";
import type { RenameRuleType } from "#libs/rename/types";

/** 规则类型展示名 */
export function ruleTypeName(type: RenameRuleType): string {
  switch (type) {
    case "replace":
      return m.rename_rule_replace();
    case "case":
      return m.rename_rule_case();
    case "serial":
      return m.rename_rule_serial();
    case "affix":
      return m.rename_rule_affix();
  }
}
