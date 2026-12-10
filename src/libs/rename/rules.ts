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
    case "find-delete": {
      const rule: RenameRule = {
        ...base,
        type,
        mode: "text",
        content: "",
        matchCase: false,
      };
      return rule;
    }
    case "range-delete": {
      const rule: RenameRule = { ...base, type, start: 0, end: 0 };
      return rule;
    }
    case "range-keep": {
      const rule: RenameRule = { ...base, type, start: 0, end: -1 };
      return rule;
    }
    case "type-delete": {
      const rule: RenameRule = {
        ...base,
        type,
        digits: false,
        letters: false,
        whitespace: false,
        symbols: false,
        chinese: false,
      };
      return rule;
    }
    case "chinese-convert": {
      const rule: RenameRule = { ...base, type, direction: "to-traditional" };
      return rule;
    }
    case "case-convert": {
      const rule: RenameRule = { ...base, type, mode: "lower" };
      return rule;
    }
    case "width-convert": {
      const rule: RenameRule = { ...base, type, mode: "to-half" };
      return rule;
    }
    case "pinyin-convert": {
      const rule: RenameRule = { ...base, type, format: "lower", separator: "" };
      return rule;
    }
    case "insert-dynamic": {
      const rule: RenameRule = {
        ...base,
        type,
        template: "{now:%Y%m%d_%H%M%S}",
        position: -1,
      };
      return rule;
    }
    case "replace-dynamic": {
      const rule: RenameRule = { ...base, type, template: "{now:%Y%m%d_%H%M%S}" };
      return rule;
    }
  }
}
