import { describe, expect, it } from "vitest";
import {
  adjustPair,
  normalizeWidths,
  parseStoredWidths,
  serializeWidths,
  templateFor,
  type ColumnWidths,
} from "#libs/rename/columns";

// 列宽纯函数单测：换算、钳制、模板生成；拖拽事件本身由组件测试覆盖。

const widths: ColumnWidths = { name: 32, path: 23, preview: 45 };

describe("normalizeWidths", () => {
  it("缩放到总和 100", () => {
    expect(normalizeWidths({ name: 16, path: 16, preview: 16 })).toEqual({
      name: 33.3,
      path: 33.3,
      preview: 33.3,
    });
  });

  it("非法总和回落默认", () => {
    expect(normalizeWidths({ name: 0, path: 0, preview: 0 })).toEqual({
      name: 32,
      path: 23,
      preview: 45,
    });
  });
});

describe("adjustPair", () => {
  it("按差值调整且对子和不变", () => {
    expect(adjustPair(30, 70, 10, 5)).toEqual([40, 60]);
  });

  it("上钳制：不超过对子减最小值", () => {
    expect(adjustPair(30, 70, 100, 10)).toEqual([90, 10]);
  });

  it("下钳制：不低于最小值", () => {
    expect(adjustPair(30, 70, -100, 10)).toEqual([10, 90]);
  });

  it("容器过窄时原样返回", () => {
    expect(adjustPair(8, 8, 5, 10)).toEqual([8, 8]);
  });
});

describe("templateFor", () => {
  it("路径列显示时五列模板含两条分隔条", () => {
    expect(templateFor(widths, true)).toBe(
      "minmax(0,32fr) 8px minmax(0,23fr) 8px minmax(0,45fr) auto",
    );
  });

  it("路径列隐藏时四列模板含一条分隔条", () => {
    expect(templateFor(widths, false)).toBe("minmax(0,32fr) 8px minmax(0,45fr) auto");
  });
});

describe("parseStoredWidths", () => {
  it("缺失回落空", () => {
    expect(parseStoredWidths(null)).toBeNull();
  });

  it("非法 JSON 回落空", () => {
    expect(parseStoredWidths("{oops")).toBeNull();
  });

  it("字段缺失或非正数回落空", () => {
    expect(parseStoredWidths("{}")).toBeNull();
    expect(parseStoredWidths('{"name":0,"path":20,"preview":80}')).toBeNull();
  });

  it("合法存量归一化", () => {
    expect(parseStoredWidths('{"name":10,"path":10,"preview":10}')).toEqual({
      name: 33.3,
      path: 33.3,
      preview: 33.3,
    });
  });

  it("序列化往返一致", () => {
    expect(parseStoredWidths(serializeWidths(widths))).toEqual(widths);
  });
});
