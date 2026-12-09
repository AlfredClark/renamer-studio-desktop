import { describe, expect, it } from "vitest";
import { splitPath } from "#libs/rename/preview";

// 路径拆分单测：重命名语义已迁后端，此处只覆盖仍归前端的路径工具。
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
