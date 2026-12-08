// 规则工厂：按类型创建带默认参数的规则，调用方只传类型与标识。
import type {
  AffixRule,
  CaseRule,
  RenameRule,
  RenameRuleType,
  ReplaceRule,
  SerialRule,
} from "./types";

/** 按类型创建带默认参数的规则 */
export function createRule(type: RenameRuleType, id: string): RenameRule {
  const base = { id, enabled: true };
  switch (type) {
    case "replace": {
      const rule: ReplaceRule = {
        ...base,
        type,
        find: "",
        replaceWith: "",
        useRegex: false,
        matchCase: false,
      };
      return rule;
    }
    case "case": {
      const rule: CaseRule = { ...base, type, mode: "lower" };
      return rule;
    }
    case "serial": {
      const rule: SerialRule = {
        ...base,
        type,
        start: 1,
        step: 1,
        digits: 3,
        position: "prefix",
        separator: "_",
      };
      return rule;
    }
    case "affix": {
      const rule: AffixRule = { ...base, type, position: "prefix", text: "" };
      return rule;
    }
  }
}
