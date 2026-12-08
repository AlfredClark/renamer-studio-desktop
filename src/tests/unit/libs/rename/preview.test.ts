import { describe, expect, it } from "vitest";
import { isRegexValid, previewNames, splitPath, splitStemExt } from "#libs/rename/preview";
import type { FileItem, RenameRule } from "#libs/rename/types";

// 纯函数引擎单测：规则语义、组合顺序、冲突三类与路径拆分，全部确定性断言。

function file(id: string, name: string): FileItem {
  return { id, dir: "/tmp", name };
}

describe("splitStemExt", () => {
  it("拆分主名与扩展名", () => {
    expect(splitStemExt("photo.jpg")).toEqual({ stem: "photo", ext: ".jpg" });
  });

  it("无扩展名时扩展为空", () => {
    expect(splitStemExt("README")).toEqual({ stem: "README", ext: "" });
  });

  it("点开头文件名视为无扩展名", () => {
    expect(splitStemExt(".gitignore")).toEqual({ stem: ".gitignore", ext: "" });
  });

  it("多点文件名取最后一段为扩展名", () => {
    expect(splitStemExt("archive.tar.gz")).toEqual({ stem: "archive.tar", ext: ".gz" });
  });
});

describe("splitPath", () => {
  it("拆分 POSIX 路径", () => {
    expect(splitPath("/tmp/photos/a.jpg")).toEqual({ dir: "/tmp/photos", name: "a.jpg" });
  });

  it("拆分 Windows 路径", () => {
    expect(splitPath("C:\\Users\\a\\b.jpg")).toEqual({ dir: "C:\\Users\\a", name: "b.jpg" });
  });

  it("裸文件名目录为空", () => {
    expect(splitPath("a.jpg")).toEqual({ dir: "", name: "a.jpg" });
  });

  it("容忍末尾分隔符", () => {
    expect(splitPath("/tmp/photos/")).toEqual({ dir: "/tmp", name: "photos" });
  });
});

describe("isRegexValid", () => {
  it("合法与非法正则", () => {
    expect(isRegexValid("\\d+")).toBe(true);
    expect(isRegexValid("([")).toBe(false);
  });
});

describe("previewNames", () => {
  it("无规则时原样返回，扩展名保留", () => {
    const rows = previewNames([file("1", "a.jpg")], []);
    expect(rows).toEqual([{ id: "1", original: "a.jpg", preview: "a.jpg", conflicts: [] }]);
  });

  it("空文件列表返回空数组", () => {
    expect(previewNames([], [])).toEqual([]);
  });

  it("查找替换默认忽略大小写", () => {
    const rule: RenameRule = {
      id: "r",
      enabled: true,
      type: "replace",
      find: "IMG",
      replaceWith: "pic",
      useRegex: false,
      matchCase: false,
    };
    const rows = previewNames([file("1", "img_01.jpg")], [rule]);
    expect(rows[0].preview).toBe("pic_01.jpg");
  });

  it("区分大小写开关生效", () => {
    const rule: RenameRule = {
      id: "r",
      enabled: true,
      type: "replace",
      find: "IMG",
      replaceWith: "pic",
      useRegex: false,
      matchCase: true,
    };
    const rows = previewNames([file("1", "img_01.jpg")], [rule]);
    expect(rows[0].preview).toBe("img_01.jpg");
  });

  it("正则替换生效，非法正则整条跳过", () => {
    const ok: RenameRule = {
      id: "r1",
      enabled: true,
      type: "replace",
      find: "\\d+",
      replaceWith: "#",
      useRegex: true,
      matchCase: false,
    };
    expect(previewNames([file("1", "img01.jpg")], [ok])[0].preview).toBe("img#.jpg");
    const bad: RenameRule = {
      id: "r2",
      enabled: true,
      type: "replace",
      find: "([",
      replaceWith: "#",
      useRegex: true,
      matchCase: false,
    };
    expect(previewNames([file("1", "img01.jpg")], [bad])[0].preview).toBe("img01.jpg");
  });

  it("空查找串不生效", () => {
    const rule: RenameRule = {
      id: "r",
      enabled: true,
      type: "replace",
      find: "",
      replaceWith: "x",
      useRegex: false,
      matchCase: false,
    };
    expect(previewNames([file("1", "a.jpg")], [rule])[0].preview).toBe("a.jpg");
  });

  it("大小写三种模式", () => {
    const upper: RenameRule = { id: "u", enabled: true, type: "case", mode: "upper" };
    const lower: RenameRule = { id: "l", enabled: true, type: "case", mode: "lower" };
    const cap: RenameRule = { id: "c", enabled: true, type: "case", mode: "capitalize" };
    expect(previewNames([file("1", "AbC.jpg")], [upper])[0].preview).toBe("ABC.jpg");
    expect(previewNames([file("1", "AbC.jpg")], [lower])[0].preview).toBe("abc.jpg");
    expect(previewNames([file("1", "my-photo_day.jpg")], [cap])[0].preview).toBe(
      "My-Photo_Day.jpg",
    );
  });

  it("序号按文件位置递增并补零", () => {
    const rule: RenameRule = {
      id: "s",
      enabled: true,
      type: "serial",
      start: 1,
      step: 1,
      digits: 3,
      position: "prefix",
      separator: "_",
    };
    const rows = previewNames([file("1", "a.jpg"), file("2", "b.jpg")], [rule]);
    expect(rows[0].preview).toBe("001_a.jpg");
    expect(rows[1].preview).toBe("002_b.jpg");
  });

  it("序号后缀与自定义分隔符", () => {
    const rule: RenameRule = {
      id: "s",
      enabled: true,
      type: "serial",
      start: 5,
      step: 5,
      digits: 2,
      position: "suffix",
      separator: "-",
    };
    const rows = previewNames([file("1", "a.jpg"), file("2", "b.jpg")], [rule]);
    expect(rows[0].preview).toBe("a-05.jpg");
    expect(rows[1].preview).toBe("b-10.jpg");
  });

  it("前后缀规则作用于主名", () => {
    const pre: RenameRule = {
      id: "p",
      enabled: true,
      type: "affix",
      position: "prefix",
      text: "new_",
    };
    const suf: RenameRule = {
      id: "s",
      enabled: true,
      type: "affix",
      position: "suffix",
      text: "_v2",
    };
    expect(previewNames([file("1", "a.jpg")], [pre])[0].preview).toBe("new_a.jpg");
    expect(previewNames([file("1", "a.jpg")], [suf])[0].preview).toBe("a_v2.jpg");
  });

  it("规则按序列顺序组合生效", () => {
    const replace: RenameRule = {
      id: "r",
      enabled: true,
      type: "replace",
      find: "a",
      replaceWith: "b",
      useRegex: false,
      matchCase: false,
    };
    const affix: RenameRule = {
      id: "a",
      enabled: true,
      type: "affix",
      position: "prefix",
      text: "x_",
    };
    expect(previewNames([file("1", "a.jpg")], [replace, affix])[0].preview).toBe("x_b.jpg");
  });

  it("禁用规则不参与预览", () => {
    const rule: RenameRule = {
      id: "r",
      enabled: false,
      type: "replace",
      find: "a",
      replaceWith: "b",
      useRegex: false,
      matchCase: false,
    };
    expect(previewNames([file("1", "a.jpg")], [rule])[0].preview).toBe("a.jpg");
  });

  it("重名冲突标记", () => {
    const rule: RenameRule = {
      id: "r",
      enabled: true,
      type: "replace",
      find: "a",
      replaceWith: "x",
      useRegex: false,
      matchCase: false,
    };
    const rows = previewNames([file("1", "a.jpg"), file("2", "x.jpg")], [rule]);
    expect(rows[0].conflicts).toContain("duplicate");
    expect(rows[1].conflicts).toContain("duplicate");
  });

  it("仅大小写不同标记 case-only 而非 duplicate", () => {
    const rows = previewNames([file("1", "A.jpg"), file("2", "a.jpg")], []);
    expect(rows[0].conflicts).toEqual(["case-only"]);
    expect(rows[1].conflicts).toEqual(["case-only"]);
  });

  it("空名与非法字符标记", () => {
    const empty: RenameRule = {
      id: "e",
      enabled: true,
      type: "replace",
      find: "a",
      replaceWith: "",
      useRegex: false,
      matchCase: false,
    };
    expect(previewNames([file("1", "a.jpg")], [empty])[0].conflicts).toContain("empty");
    const illegal: RenameRule = {
      id: "i",
      enabled: true,
      type: "replace",
      find: "a",
      replaceWith: "x/y",
      useRegex: false,
      matchCase: false,
    };
    expect(previewNames([file("1", "a.jpg")], [illegal])[0].conflicts).toContain("illegal-chars");
  });
});
