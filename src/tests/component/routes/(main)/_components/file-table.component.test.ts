import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import FileTable from "../../../../../routes/(main)/_components/file-table.svelte";
import type { PreviewRow } from "#libs/rename/types";

// bits-ui 滚动区在 jsdom 下缺失浏览器 API，就地补齐（ResizeObserver 取自元素所属 window）。
if (typeof ResizeObserver === "undefined") {
  const stub = class {
    observe(): void {}
    unobserve(): void {}
    disconnect(): void {}
  } as unknown as typeof ResizeObserver;
  globalThis.ResizeObserver = stub;
  window.ResizeObserver = stub;
}

// 右栏文件表：空态、冲突徽标、移除回调。

afterEach(() => {
  cleanup();
});

describe("文件表", () => {
  it("空时展示拖放提示", () => {
    render(FileTable, { props: { rows: [], onRemove: vi.fn() } });

    expect(screen.getByText("No files yet, drag and drop to add")).not.toBeNull();
  });

  it("渲染新旧名对照与冲突徽标", () => {
    const rows: PreviewRow[] = [
      { id: "1", original: "a.jpg", preview: "b.jpg", conflicts: [] },
      { id: "2", original: "b.jpg", preview: "b.jpg", conflicts: ["duplicate"] },
    ];
    render(FileTable, { props: { rows, onRemove: vi.fn() } });

    expect(screen.getByText("Original name")).not.toBeNull();
    expect(screen.getByText("Preview")).not.toBeNull();
    expect(screen.getByText("Duplicate name")).not.toBeNull();
  });

  it("移除按钮回传标识", async () => {
    const user = userEvent.setup();
    const onRemove = vi.fn();
    const rows: PreviewRow[] = [{ id: "1", original: "a.jpg", preview: "a.jpg", conflicts: [] }];
    render(FileTable, { props: { rows, onRemove } });

    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(onRemove).toHaveBeenCalledWith("1");
  });
});
