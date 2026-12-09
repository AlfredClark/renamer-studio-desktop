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
  }
}
