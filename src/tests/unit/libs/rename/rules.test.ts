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

  it("查找删除默认文本空内容不区分大小写", () => {
    expect(createRule("find-delete", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "find-delete",
      mode: "text",
      content: "",
      matchCase: false,
    });
  });

  it("区间删除默认起止相等原样返回", () => {
    expect(createRule("range-delete", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "range-delete",
      start: 0,
      end: 0,
    });
  });

  it("区间裁剪默认保留全部", () => {
    expect(createRule("range-keep", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "range-keep",
      start: 0,
      end: -1,
    });
  });

  it("类型删除默认全假原样返回", () => {
    expect(createRule("type-delete", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "type-delete",
      digits: false,
      letters: false,
      whitespace: false,
      symbols: false,
      chinese: false,
    });
  });

  it("简繁转换默认简转繁", () => {
    expect(createRule("chinese-convert", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "chinese-convert",
      direction: "to-traditional",
    });
  });

  it("大小写转换默认全部小写", () => {
    expect(createRule("case-convert", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "case-convert",
      mode: "lower",
    });
  });

  it("全角半角转换默认转半角", () => {
    expect(createRule("width-convert", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "width-convert",
      mode: "to-half",
    });
  });

  it("拼音转换默认全小写空分隔符", () => {
    expect(createRule("pinyin-convert", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "pinyin-convert",
      format: "lower",
      separator: "",
    });
  });

  it("插入动态值默认当前时间模板与末尾位置", () => {
    expect(createRule("insert-dynamic", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "insert-dynamic",
      template: "{now:%Y%m%d_%H%M%S}",
      position: -1,
    });
  });

  it("替换为动态值默认当前时间模板", () => {
    expect(createRule("replace-dynamic", "r")).toEqual({
      id: "r",
      enabled: true,
      type: "replace-dynamic",
      template: "{now:%Y%m%d_%H%M%S}",
    });
  });
});
