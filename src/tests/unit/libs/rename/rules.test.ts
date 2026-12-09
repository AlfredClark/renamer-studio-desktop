import { describe, expect, it } from "vitest";
import { createRule } from "#libs/rename/rules";

// 规则工厂单测：两种查找类型默认参数符合产品约定。
describe("createRule", () => {
  it("常规查找默认空字面量不区分大小写", () => {
    expect(createRule("plain-replace", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "plain-replace",
      find: "",
      replaceWith: "",
      matchCase: false,
    });
  });

  it("正则查找默认空表达式不区分大小写", () => {
    expect(createRule("regex-replace", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "regex-replace",
      find: "",
      replaceWith: "",
      matchCase: false,
    });
  });
});
