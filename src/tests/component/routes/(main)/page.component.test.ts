import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import Page from "../../../../routes/(main)/+page.svelte";

// 首页工作台：拖放加入文件、添加规则实时预览、清空；无运行时降级不断渲染。
// paneforge 在 jsdom 下缺浏览器 API，就地补齐（同关于页测试）。

if (!Element.prototype.hasPointerCapture) {
  Element.prototype.hasPointerCapture = () => false;
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
}
if (!Element.prototype.hasPointerCapture) {
  Element.prototype.hasPointerCapture = () => false;
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
}
if (!Element.prototype.scrollIntoView) {
  Element.prototype.scrollIntoView = () => {};
}
if (typeof ResizeObserver === "undefined") {
  const stub = class {
    observe(): void {}
    unobserve(): void {}
    disconnect(): void {}
  } as unknown as typeof ResizeObserver;
  globalThis.ResizeObserver = stub;
  window.ResizeObserver = stub;
}

const onDragDropEventMock = vi.hoisted(() => vi.fn());
const getCurrentWebviewMock = vi.hoisted(() => vi.fn());
const openDialogMock = vi.hoisted(() => vi.fn());
const toastMocks = vi.hoisted(() => ({
  info: vi.fn(),
  warning: vi.fn(),
  error: vi.fn(),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: getCurrentWebviewMock,
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: openDialogMock,
}));

vi.mock("#libs/utils/toast", () => ({ toast: toastMocks }));

type DropHandler = (event: { payload: { type: string; paths?: string[] } }) => void;

function dropHandler(): DropHandler {
  const calls = onDragDropEventMock.mock.calls as [DropHandler][];
  expect(calls.length).toBeGreaterThan(0);
  return calls[0][0];
}

beforeEach(() => {
  vi.clearAllMocks();
  getCurrentWebviewMock.mockReturnValue({ onDragDropEvent: onDragDropEventMock });
  onDragDropEventMock.mockResolvedValue(() => {});
  openDialogMock.mockResolvedValue(null);
});

afterEach(() => {
  cleanup();
  // bits-ui 弹窗打开时给 body 加滚动锁定样式，卸载后手动清理，避免泄漏拦截后续点击。
  document.body.removeAttribute("style");
});

describe("首页工作台", () => {
  it("渲染左右栏与空态", async () => {
    render(Page);

    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    expect(screen.getByText("Operation sequence")).not.toBeNull();
    expect(screen.getByText("File list")).not.toBeNull();
    expect(screen.getByText("No rules yet, add one above")).not.toBeNull();
    expect(screen.getByText("No files yet, drag and drop to add")).not.toBeNull();
    expect(screen.getByText("0 files · 0 rules · 0 conflicts")).not.toBeNull();
  });

  it("无运行时降级不断渲染", () => {
    getCurrentWebviewMock.mockImplementation(() => {
      throw new Error("no runtime");
    });
    render(Page);

    expect(screen.getByText("Operation sequence")).not.toBeNull();
  });

  it("拖入显示释放提示，释放后加入文件", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    dropHandler()({ payload: { type: "enter" } });
    expect(await screen.findByText("Release to add files")).not.toBeNull();

    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt", "/tmp/b.txt"] } });
    expect(await screen.findByText("2 files · 0 rules · 0 conflicts")).not.toBeNull();

    await user.click(screen.getByRole("button", { name: "Clear list" }));
    expect(await screen.findByText("No files yet, drag and drop to add")).not.toBeNull();
  });

  it("选择文件加入列表", async () => {
    const user = userEvent.setup();
    openDialogMock.mockResolvedValue(["/tmp/c.txt", "/tmp/d.txt"]);
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    await user.click(screen.getByRole("button", { name: "Select files" }));
    expect(await screen.findByText("2 files · 0 rules · 0 conflicts")).not.toBeNull();
  });

  it("取消选择不改列表", async () => {
    const user = userEvent.setup();
    openDialogMock.mockResolvedValue(null);
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    await user.click(screen.getByRole("button", { name: "Select files" }));
    expect(await screen.findByText("No files yet, drag and drop to add")).not.toBeNull();
    expect(openDialogMock).toHaveBeenCalledWith({ multiple: true, directory: false });
  });

  it("选择失败提示并上报", async () => {
    const user = userEvent.setup();
    openDialogMock.mockRejectedValue(new Error("denied"));
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    await user.click(screen.getByRole("button", { name: "Select files" }));
    await vi.waitFor(() => {
      expect(toastMocks.error).toHaveBeenCalledWith("Failed to open file picker");
    });
  });

  it("添加规则后预览实时更新", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    // 浮层内按钮可访问名计算不可靠，按文本匹配（同字体选择器测试）。
    await user.click(await screen.findByText("Find & replace"));
    expect(await screen.findByText("1 files · 1 rules · 0 conflicts")).not.toBeNull();

    await user.type(screen.getByLabelText("Find"), "a");
    await user.type(screen.getByLabelText("Replace with"), "x");
    expect(await screen.findByText("x.txt")).not.toBeNull();
  });
});
