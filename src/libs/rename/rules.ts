// 规则工厂：按类型创建带默认参数的规则，调用方只传类型与标识。
import type { RenameRule, RenameRuleType } from "./types";

/** 按类型创建带默认参数的规则 */
export function createRule(type: RenameRuleType, id: string): RenameRule {
  const base = { id, enabled: true };
  switch (type) {
    case "plain-replace": {
      const rule: RenameRule = {
        ...base,
        type,
        find: "",
        replaceWith: "",
        matchCase: false,
      };
      return rule;
    }
    case "regex-replace": {
      const rule: RenameRule = {
        ...base,
        type,
        find: "",
        replaceWith: "",
        matchCase: false,
      };
      return rule;
    }
    case "add-prefix": {
      const rule: RenameRule = { ...base, type, text: "" };
      return rule;
    }
    case "add-suffix": {
      const rule: RenameRule = { ...base, type, text: "" };
      return rule;
    }
    case "insert-text": {
      const rule: RenameRule = { ...base, type, position: -1, text: "" };
      return rule;
    }
    case "serial-number": {
      const rule: RenameRule = {
        ...base,
        type,
        format: "#N",
        start: 0,
        step: 1,
        digits: 3,
        position: 0,
      };
      return rule;
    }
    case "serial-replace": {
      const rule: RenameRule = {
        ...base,
        type,
        format: "#N",
        start: 0,
        step: 1,
        digits: 3,
      };
      return rule;
    }
    case "serial-pad": {
      const rule: RenameRule = { ...base, type, target: "trailing", digits: 2 };
      return rule;
    }
  }
}
