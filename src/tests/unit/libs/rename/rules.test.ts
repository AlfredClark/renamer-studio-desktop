import { describe, expect, it } from "vitest";
import { createRule } from "#libs/rename/rules";

// 规则工厂单测：各类型默认参数符合产品约定。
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

  it("添加前后缀默认空文本", () => {
    expect(createRule("add-prefix", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "add-prefix",
      text: "",
    });
    expect(createRule("add-suffix", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "add-suffix",
      text: "",
    });
  });

  it("插入字符默认位置为末尾", () => {
    expect(createRule("insert-text", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "insert-text",
      position: -1,
      text: "",
    });
  });

  it("插入序号默认格式与起点", () => {
    expect(createRule("serial-number", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "serial-number",
      format: "#N",
      start: 0,
      step: 1,
      digits: 3,
      position: 0,
    });
  });

  it("替换为序号默认整名替换", () => {
    expect(createRule("serial-replace", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "serial-replace",
      format: "#N",
      start: 0,
      step: 1,
      digits: 3,
    });
  });

  it("序号补齐默认补末尾两位", () => {
    expect(createRule("serial-pad", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "serial-pad",
      target: "trailing",
      digits: 2,
    });
  });
});
