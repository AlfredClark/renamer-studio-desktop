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
  localStorage.clear();
});

describe("文件表", () => {
  it("空时展示拖放提示", () => {
    render(FileTable, { props: { rows: [], showPath: false, dirs: new Map(), onRemove: vi.fn() } });

    expect(screen.getByText("No files yet, drag and drop to add")).not.toBeNull();
  });

  it("渲染新旧名对照与冲突徽标", () => {
    const rows: PreviewRow[] = [
      { id: "1", original: "a.jpg", preview: "b.jpg", conflicts: [] },
      { id: "2", original: "b.jpg", preview: "b.jpg", conflicts: ["duplicate"] },
    ];
    render(FileTable, { props: { rows, showPath: false, dirs: new Map(), onRemove: vi.fn() } });

    expect(screen.getByText("Original name")).not.toBeNull();
    expect(screen.getByText("Preview")).not.toBeNull();
    expect(screen.getByText("Duplicate name")).not.toBeNull();
  });

  it("列头点击切换排序并回传键", async () => {
    const user = userEvent.setup();
    const onSort = vi.fn();
    const rows: PreviewRow[] = [{ id: "1", original: "a.txt", preview: "b.txt", conflicts: [] }];
    render(FileTable, {
      props: { rows, showPath: true, dirs: new Map([["1", "/tmp"]]), onSort, onRemove: vi.fn() },
    });

    // 无排序态：两列都是双向图标
    expect(screen.getAllByRole("button", { name: "Sort by name" })).toHaveLength(1);
    await user.click(screen.getByRole("button", { name: "Sort by name" }));
    expect(onSort).toHaveBeenCalledWith("name");
    await user.click(screen.getByRole("button", { name: "Sort by path" }));
    expect(onSort).toHaveBeenCalledWith("path");
  });

  it("排序状态切换指示图标", () => {
    const rows: PreviewRow[] = [{ id: "1", original: "a.txt", preview: "b.txt", conflicts: [] }];
    const { unmount } = render(FileTable, {
      props: {
        rows,
        showPath: true,
        dirs: new Map([["1", "/tmp"]]),
        sort: { key: "name", order: "asc" },
        onRemove: vi.fn(),
      },
    });

    const nameHeader = screen.getByRole("button", { name: "Sort by name" });
    expect(nameHeader.querySelector("svg.lucide-arrow-up")).not.toBeNull();
    const pathHeader = screen.getByRole("button", { name: "Sort by path" });
    expect(pathHeader.querySelector("svg.lucide-chevrons-up-down")).not.toBeNull();
    unmount();

    render(FileTable, {
      props: {
        rows,
        showPath: true,
        dirs: new Map([["1", "/tmp"]]),
        sort: { key: "name", order: "desc" },
        onRemove: vi.fn(),
      },
    });
    expect(
      screen.getByRole("button", { name: "Sort by name" }).querySelector("svg.lucide-arrow-down"),
    ).not.toBeNull();
  });

  it("路径列默认隐藏，显隐切换列与分隔条", () => {
    const rows: PreviewRow[] = [{ id: "1", original: "a.txt", preview: "b.txt", conflicts: [] }];
    const dirs = new Map([["1", "/tmp"]]);
    const { unmount } = render(FileTable, {
      props: { rows, showPath: false, dirs, onRemove: vi.fn() },
    });

    expect(screen.queryByText("Path")).toBeNull();
    expect(screen.queryByText("/tmp")).toBeNull();
    expect(screen.getAllByRole("slider", { name: "Resize column" })).toHaveLength(1);

    unmount();
    render(FileTable, { props: { rows, showPath: true, dirs, onRemove: vi.fn() } });

    expect(screen.getByText("Path")).not.toBeNull();
    expect(screen.getByText("/tmp")).not.toBeNull();
    expect(screen.getAllByRole("slider", { name: "Resize column" })).toHaveLength(2);
  });

  it("方向键调整列宽并落盘", async () => {
    const user = userEvent.setup();
    const rows: PreviewRow[] = [{ id: "1", original: "a.txt", preview: "b.txt", conflicts: [] }];
    render(FileTable, {
      props: { rows, showPath: false, dirs: new Map(), onRemove: vi.fn() },
    });

    const divider = screen.getByRole("slider", { name: "Resize column" });
    divider.focus();
    await user.keyboard("{ArrowRight}");

    const stored = JSON.parse(localStorage.getItem("app.file-list-widths") ?? "{}") as Record<
      string,
      number
    >;
    expect(stored.name).toBe(34);
    expect(stored.preview).toBe(43);
  });

  it("移除按钮回传标识", async () => {
    const user = userEvent.setup();
    const onRemove = vi.fn();
    const rows: PreviewRow[] = [{ id: "1", original: "a.jpg", preview: "a.jpg", conflicts: [] }];
    render(FileTable, { props: { rows, showPath: false, dirs: new Map(), onRemove } });

    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(onRemove).toHaveBeenCalledWith("1");
  });

  it("预览三态颜色：未变化淡色、变化正常色、冲突危险色", () => {
    const rows: PreviewRow[] = [
      { id: "1", original: "a.txt", preview: "b.txt", conflicts: [] },
      { id: "2", original: "same.txt", preview: "same.txt", conflicts: [] },
      { id: "3", original: "c.txt", preview: "c.txt", conflicts: ["duplicate"] },
    ];
    render(FileTable, { props: { rows, showPath: false, dirs: new Map(), onRemove: vi.fn() } });

    // 变化：正常色（无淡色无危险色）
    const changed = screen.getByText("b.txt");
    expect(changed.className).not.toContain("text-muted-foreground");
    expect(changed.className).not.toContain("text-destructive");

    // 未变化：原名与预览名各一处，仅预览处淡色
    const unchanged = screen.getAllByText("same.txt");
    expect(unchanged).toHaveLength(2);
    expect(unchanged.filter((el) => el.className.includes("text-muted-foreground"))).toHaveLength(
      1,
    );

    // 冲突：危险色优先，即使预览与原名一致也不淡色
    const conflicted = screen.getAllByText("c.txt");
    expect(conflicted).toHaveLength(2);
    expect(conflicted.filter((el) => el.className.includes("text-destructive"))).toHaveLength(1);
    expect(conflicted.filter((el) => el.className.includes("text-muted-foreground"))).toHaveLength(
      0,
    );
  });
});
