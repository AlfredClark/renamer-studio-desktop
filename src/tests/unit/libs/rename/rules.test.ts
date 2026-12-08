import { describe, expect, it } from "vitest";
import { createRule } from "#libs/rename/rules";

// 规则工厂单测：四种类型默认参数符合产品约定。
describe("createRule", () => {
  it("查找替换默认字面量不区分大小写", () => {
    expect(createRule("replace", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "replace",
      find: "",
      replaceWith: "",
      useRegex: false,
      matchCase: false,
    });
  });

  it("大小写默认全小写", () => {
    expect(createRule("case", "c")).toEqual({
      id: "c",
      enabled: true,
      type: "case",
      mode: "lower",
    });
  });

  it("序号默认 1 起步进 1 补零三位名前", () => {
    expect(createRule("serial", "s")).toEqual({
      id: "s",
      enabled: true,
      type: "serial",
      start: 1,
      step: 1,
      digits: 3,
      position: "prefix",
      separator: "_",
    });
  });

  it("前后缀默认名前空文本", () => {
    expect(createRule("affix", "a")).toEqual({
      id: "a",
      enabled: true,
      type: "affix",
      position: "prefix",
      text: "",
    });
  });
});
