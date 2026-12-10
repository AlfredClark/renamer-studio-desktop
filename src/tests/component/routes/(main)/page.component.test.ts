import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import Page from "../../../../routes/(main)/+page.svelte";
import type { FileItem, PreviewReport, RenameRule } from "#libs/rename/types";

// 首页工作台：拖放加入文件、后端预览、应用闭环；命令层整体 mock，只验证接线。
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
  success: vi.fn(),
  error: vi.fn(),
}));
const previewNamesMock = vi.hoisted(() => vi.fn());
const applyRenameMock = vi.hoisted(() => vi.fn());
const listFavoritesMock = vi.hoisted(() => vi.fn());
const listFavoriteDetailsMock = vi.hoisted(() => vi.fn());
const saveFavoriteMock = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: getCurrentWebviewMock,
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: openDialogMock,
}));

vi.mock("#libs/utils/toast", () => ({ toast: toastMocks }));

// 命令层整体替身：预览走字面量替换的最小实现（引擎语义由 cargo test 覆盖），
// 应用默认成功，常用列表默认空；各用例按需覆写。
vi.mock("#libs/commands", () => ({
  default: {
    previewNames: previewNamesMock,
    applyRename: applyRenameMock,
    listFavorites: listFavoritesMock,
    listFavoriteDetails: listFavoriteDetailsMock,
    saveFavorite: saveFavoriteMock,
  },
  commands: {
    previewNames: previewNamesMock,
    applyRename: applyRenameMock,
    listFavorites: listFavoritesMock,
    listFavoriteDetails: listFavoriteDetailsMock,
    saveFavorite: saveFavoriteMock,
  },
}));

type DropHandler = (event: { payload: { type: string; paths?: string[] } }) => void;

function dropHandler(): DropHandler {
  const calls = onDragDropEventMock.mock.calls as [DropHandler][];
  expect(calls.length).toBeGreaterThan(0);
  return calls[0][0];
}

/** 断言两行在文档中的前后顺序 */
function expectOrder(first: string, second: string): void {
  const firstNode = screen.getByText(first);
  const secondNode = screen.getByText(second);
  expect(
    firstNode.compareDocumentPosition(secondNode) & Node.DOCUMENT_POSITION_FOLLOWING,
  ).toBeTruthy();
}

/** 最小预览实现：启用的规则按序作用于主名（语义近似，精确语义由 cargo test 覆盖） */
function literalPreview(files: FileItem[], rules: RenameRule[]): PreviewReport {
  const rows = files.map((file, fileIndex) => {
    const dot = file.name.lastIndexOf(".");
    const stem = dot <= 0 ? file.name : file.name.slice(0, dot);
    const ext = dot <= 0 ? "" : file.name.slice(dot);
    const next = rules
      .filter((rule) => rule.enabled)
      .reduce((current, rule) => {
        switch (rule.type) {
          case "plain-replace":
          case "regex-replace":
            if (rule.find === "") return current;
            return current.split(rule.find).join(rule.replaceWith);
          case "add-prefix":
            return rule.text + current;
          case "add-suffix":
            return current + rule.text;
          case "insert-text": {
            const chars = [...current];
            const index =
              rule.position < 0
                ? Math.max(0, chars.length + rule.position + 1)
                : Math.min(rule.position, chars.length);
            return `${chars.slice(0, index).join("")}${rule.text}${chars.slice(index).join("")}`;
          }
          case "serial-number": {
            const width = Math.max(1, rule.digits);
            const raw = String(Math.max(0, rule.start + fileIndex * rule.step));
            const padded = raw.length >= width ? raw : "0".repeat(width - raw.length) + raw;
            const numbered = rule.format.split("#N").join(padded);
            const chars = [...current];
            const index =
              rule.position < 0
                ? Math.max(0, chars.length + rule.position + 1)
                : Math.min(rule.position, chars.length);
            return `${chars.slice(0, index).join("")}${numbered}${chars.slice(index).join("")}`;
          }
          case "serial-replace": {
            if (rule.format === "") return current;
            const width = Math.max(1, rule.digits);
            const raw = String(Math.max(0, rule.start + fileIndex * rule.step));
            const padded = raw.length >= width ? raw : "0".repeat(width - raw.length) + raw;
            return rule.format.split("#N").join(padded);
          }
          case "serial-pad": {
            const width = Math.max(1, rule.digits);
            const found =
              rule.target === "trailing" ? current.match(/(\d+)$/) : current.match(/(\d+)/);
            if (found === null || found.index === undefined) return current;
            const digits = found[1] ?? "";
            if (digits === "") return current;
            const padded =
              digits.length >= width ? digits : "0".repeat(width - digits.length) + digits;
            return (
              current.slice(0, found.index) + padded + current.slice(found.index + digits.length)
            );
          }
          case "find-delete": {
            if (rule.content === "") return current;
            if (rule.mode === "text") {
              return current.split(rule.content).join("");
            }
            try {
              return current.replace(new RegExp(rule.content, rule.matchCase ? "g" : "gi"), "");
            } catch {
              return current;
            }
          }
          case "range-delete":
          case "range-keep": {
            const chars = [...current];
            const resolve = (position: number): number =>
              position < 0
                ? Math.max(0, chars.length + position + 1)
                : Math.min(position, chars.length);
            const from = resolve(rule.start);
            const to = resolve(rule.end);
            if (from === to) return rule.type === "range-delete" ? current : "";
            if (from < to) {
              const kept =
                rule.type === "range-delete"
                  ? [...chars.slice(0, from), ...chars.slice(to)]
                  : chars.slice(from, to);
              return kept.join("");
            }
            return rule.type === "range-delete"
              ? chars.slice(to, from).join("")
              : [...chars.slice(0, to), ...chars.slice(from)].join("");
          }
          case "type-delete": {
            if (!(rule.digits || rule.letters || rule.whitespace || rule.symbols || rule.chinese)) {
              return current;
            }
            const isChinese = (value: string): boolean =>
              /[\u3400-\u4DBF\u4E00-\u9FFF]/.test(value);
            return [...current]
              .filter((value) => {
                const remove =
                  (rule.digits && /[0-9]/.test(value)) ||
                  (rule.letters && /[A-Za-z]/.test(value)) ||
                  (rule.whitespace && /\s/.test(value)) ||
                  (rule.chinese && isChinese(value)) ||
                  (rule.symbols &&
                    !(/[A-Za-z0-9]/.test(value) || /\s/.test(value) || isChinese(value)));
                return !remove;
              })
              .join("");
          }
          case "chinese-convert": {
            // 测试桩不内嵌 OpenCC 词库，原样透传；精确语义由 cargo test 覆盖
            return current;
          }
          case "case-convert": {
            if (rule.mode === "upper") return current.toUpperCase();
            if (rule.mode === "lower") return current.toLowerCase();
            if (rule.mode === "toggle") {
              return [...current]
                .map((value) => {
                  if (value >= "a" && value <= "z") return value.toUpperCase();
                  if (value >= "A" && value <= "Z") return value.toLowerCase();
                  return value;
                })
                .join("");
            }
            if (rule.mode === "capitalize") {
              return current.length === 0 ? current : current[0].toUpperCase() + current.slice(1);
            }
            let out = "";
            let wordStart = true;
            for (const value of current) {
              if (/\s/.test(value)) {
                out += value;
                wordStart = true;
              } else if (wordStart) {
                out += value.toUpperCase();
                wordStart = false;
              } else {
                out += value;
              }
            }
            return out;
          }
          case "width-convert": {
            // 全角与半角测试桩只覆盖 ASCII 可打印区 + 空格；精确语义由 cargo test 覆盖
            const convert = (value: string): string => {
              const code = value.codePointAt(0) ?? 0;
              if (rule.mode === "to-half") {
                if (value === "　") return " ";
                if (code >= 0xff01 && code <= 0xff5e) return String.fromCodePoint(code - 0xfee0);
              } else {
                if (value === " ") return "　";
                if (code >= 0x21 && code <= 0x7e) return String.fromCodePoint(code + 0xfee0);
              }
              return value;
            };
            return [...current].map(convert).join("");
          }
          case "pinyin-convert": {
            // 测试桩不内嵌拼音字表，原样透传；精确语义由 cargo test 覆盖
            return current;
          }
          case "insert-dynamic":
          case "replace-dynamic": {
            // 测试桩不做文件系统采集与时间渲染，原样透传；精确语义由 cargo test 覆盖
            return current;
          }
        }
      }, stem);
    return { id: file.id, original: file.name, preview: next + ext, conflicts: [] };
  });
  return {
    rows,
    ruleValidity: rules.map((rule) => ({
      id: rule.id,
      valid: true,
      unsupportedReplacement: false,
    })),
  };
}

function mockPreviewOk(): void {
  previewNamesMock.mockImplementation((files: FileItem[], rules: RenameRule[]) => ({
    result: async () => ({ status: "ok", data: literalPreview(files, rules) }),
  }));
}

function mockApplyOk(): void {
  applyRenameMock.mockImplementation((files: FileItem[]) => ({
    result: async () => ({
      status: "ok",
      data: {
        executed: true,
        abort: null,
        results: files.map((file) => ({
          id: file.id,
          outcome: { outcome: "renamed" },
          detail: null,
        })),
      },
    }),
  }));
}

function mockFavoritesEmpty(): void {
  listFavoritesMock.mockImplementation(() => ({
    result: async () => ({ status: "ok", data: [] }),
  }));
  listFavoriteDetailsMock.mockImplementation(() => ({
    result: async () => ({ status: "ok", data: [] }),
  }));
  saveFavoriteMock.mockImplementation((name: string) => ({
    result: async () => ({ status: "ok", data: { name, overwritten: false } }),
  }));
}

beforeEach(() => {
  vi.clearAllMocks();
  getCurrentWebviewMock.mockReturnValue({ onDragDropEvent: onDragDropEventMock });
  onDragDropEventMock.mockResolvedValue(() => {});
  openDialogMock.mockResolvedValue(null);
  mockPreviewOk();
  mockApplyOk();
  mockFavoritesEmpty();
});

afterEach(() => {
  cleanup();
  localStorage.clear();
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

  it("添加规则后预览经后端更新", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    // 浮层内按钮可访问名计算不可靠，按文本匹配（同字体选择器测试）；无默认展开，悬停分组后浮出二级菜单。
    const group = (await screen.findByText("Find & replace")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));
    expect(await screen.findByText("1 files · 1 rules · 0 conflicts")).not.toBeNull();

    await user.type(screen.getByLabelText("Find"), "a");
    await user.type(screen.getByLabelText("Replace with"), "x");
    expect(await screen.findByText("x.txt")).not.toBeNull();
    expect(previewNamesMock).toHaveBeenCalled();
  });

  it("添加前缀后预览实时更新", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Add text")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    expect(await screen.findByText("Add prefix")).not.toBeNull();
    expect(await screen.findByText("Add suffix")).not.toBeNull();
    expect(await screen.findByText("Insert text")).not.toBeNull();
    await user.click(screen.getByText("Add prefix"));
    expect(await screen.findByText("1 files · 1 rules · 0 conflicts")).not.toBeNull();

    await user.type(screen.getByLabelText("Text"), "x_");
    expect(await screen.findByText("x_a.txt")).not.toBeNull();
  });

  it("添加序号后按列表位置编号", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/b.txt", "/tmp/a.txt"] } });
    await screen.findByText("2 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Insert serial number"));
    expect(await screen.findByText("2 files · 1 rules · 0 conflicts")).not.toBeNull();

    // 默认格式 #N、起始 0、步长 1、3 位、前缀：按当前列表顺序编号
    expect(await screen.findByText("000b.txt")).not.toBeNull();
    expect(await screen.findByText("001a.txt")).not.toBeNull();
  });

  it("替换为序号后整名替换", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt", "/tmp/b.txt"] } });
    await screen.findByText("2 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Replace with serial"));
    expect(await screen.findByText("2 files · 1 rules · 0 conflicts")).not.toBeNull();

    // 默认格式 #N、起始 0、步长 1、3 位：原名整体被替换
    expect(await screen.findByText("000.txt")).not.toBeNull();
    expect(await screen.findByText("001.txt")).not.toBeNull();
  });

  it("序号补齐规范末尾数字", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/img1.jpg", "/tmp/img10.jpg"] } });
    await screen.findByText("2 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Pad serial numbers"));
    expect(await screen.findByText("2 files · 1 rules · 0 conflicts")).not.toBeNull();

    // 默认补齐末尾数字到 2 位
    expect(await screen.findByText("img01.jpg")).not.toBeNull();
    expect(screen.getAllByText("img10.jpg")).toHaveLength(2);
  });

  it("点击原名列头循环切换排序，编号跟随新顺序", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/b.txt", "/tmp/a.txt", "/tmp/c.txt"] } });
    await screen.findByText("3 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Insert serial number"));
    expect(await screen.findByText("000b.txt")).not.toBeNull();

    const sortButton = () => screen.getByRole("button", { name: "Sort by name" });

    // 升序：a、b、c（等新预览落定后断言顺序）
    await user.click(sortButton());
    await vi.waitFor(() => {
      expectOrder("000a.txt", "001b.txt");
      expectOrder("001b.txt", "002c.txt");
    });

    // 降序：c、b、a
    await user.click(sortButton());
    await vi.waitFor(() => {
      expectOrder("000c.txt", "001b.txt");
      expectOrder("001b.txt", "002a.txt");
    });

    // 回到加入顺序：b、a、c
    await user.click(sortButton());
    await vi.waitFor(() => {
      expectOrder("000b.txt", "001a.txt");
      expectOrder("001a.txt", "002c.txt");
    });
  });

  it("后端预览失败保旧行并提示", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    // 回落行原名与预览名相同，两个位置都有
    expect(await screen.findAllByText("a.txt")).toHaveLength(2);
    // 等首次后端预览结算（之后失败才提示，首次前失败按浏览器降级静默）
    await vi.waitFor(() => {
      expect(previewNamesMock).toHaveBeenCalled();
    });
    await new Promise((resolve) => setTimeout(resolve, 150));

    previewNamesMock.mockImplementation(() => ({
      result: async () => ({ status: "error", error: { kind: "Internal", message: "boom" } }),
    }));
    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));

    await vi.waitFor(() => {
      expect(toastMocks.error).toHaveBeenCalledWith("Preview update failed, showing last results");
    });
    // 旧行保留，不闪空
    expect(screen.getAllByText("a.txt")).toHaveLength(2);
  });

  /** 打开应用确认弹窗：表头应用按钮与弹窗内确认按钮重名，先点唯一的表头按钮，再在对话框域内点确认 */
  async function confirmApply(user: ReturnType<typeof userEvent.setup>): Promise<void> {
    await user.click(screen.getByRole("button", { name: "Apply changes" }));
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Apply" }));
  }

  it("应用成功后刷新文件名并提示", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));
    await user.type(screen.getByLabelText("Find"), "a");
    await user.type(screen.getByLabelText("Replace with"), "x");
    expect(await screen.findByText("x.txt")).not.toBeNull();

    await confirmApply(user);

    expect(applyRenameMock).toHaveBeenCalled();
    await vi.waitFor(() => {
      expect(toastMocks.success).toHaveBeenCalledWith("1 renamed · 0 unchanged · 0 failed");
    });
  });

  it("预检中止时提示原因且不改名", async () => {
    const user = userEvent.setup();
    applyRenameMock.mockImplementation(() => ({
      result: async () => ({
        status: "ok",
        data: { executed: false, abort: { reason: "duplicate", ids: ["1"] }, results: [] },
      }),
    }));
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));
    expect(await screen.findByText("1 files · 1 rules · 0 conflicts")).not.toBeNull();
    // 输入查找串触发后端预览，等新预览到达（预览名唯一，可做到达信号），此时应用按钮才可用
    await user.type(screen.getByLabelText("Find"), "a");
    expect(await screen.findByText(".txt")).not.toBeNull();

    await confirmApply(user);

    await vi.waitFor(() => {
      expect(toastMocks.error).toHaveBeenCalledWith("Duplicate target names, apply cancelled");
    });
    // 文件名保持原样
    expect(screen.getByText("a.txt")).not.toBeNull();
  });

  it("路径开关切换列显隐并持久化", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    expect(screen.queryByText("/tmp")).toBeNull();
    await user.click(screen.getByRole("switch", { name: "Show path" }));
    expect(await screen.findByText("/tmp")).not.toBeNull();
    expect(localStorage.getItem("app.file-list-show-path")).toBe("true");
  });

  it("清空操作一键清空规则", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    dropHandler()({ payload: { type: "drop", paths: ["/tmp/a.txt"] } });
    await screen.findByText("1 files · 0 rules · 0 conflicts");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));
    expect(await screen.findByText("1 files · 1 rules · 0 conflicts")).not.toBeNull();

    await user.click(screen.getByRole("button", { name: "Clear rules" }));
    expect(await screen.findByText("No rules yet, add one above")).not.toBeNull();
  });

  it("状态栏汇总靠右对齐", async () => {
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    const summary = screen.getByText("0 files · 0 rules · 0 conflicts");
    expect(summary.closest("div")?.className).toContain("justify-end");
  });

  it("空序列时导入常用", async () => {
    const user = userEvent.setup();
    const favoriteRule = {
      id: "old",
      enabled: true,
      type: "plain-replace",
      find: "a",
      replaceWith: "b",
      matchCase: false,
    };
    listFavoritesMock.mockImplementation(() => ({
      result: async () => ({
        status: "ok",
        data: [{ name: "去水印", ruleCount: 1, savedAt: "2026-01-02T03:04:05+00:00" }],
      }),
    }));
    listFavoriteDetailsMock.mockImplementation(() => ({
      result: async () => ({
        status: "ok",
        data: [{ name: "去水印", savedAt: "2026-01-02T03:04:05+00:00", rules: [favoriteRule] }],
      }),
    }));
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    // 等常用加载落态，避免导入时详情尚未就绪
    await vi.waitFor(() => {
      expect(listFavoriteDetailsMock).toHaveBeenCalled();
    });
    await new Promise((resolve) => setTimeout(resolve, 50));

    await user.click(screen.getByRole("combobox", { name: "Import favorite" }));
    await user.click(await screen.findByText("去水印"));

    expect(await screen.findByText("0 files · 1 rules · 0 conflicts")).not.toBeNull();
    expect(screen.getByText("Plain find")).not.toBeNull();
    await vi.waitFor(() => {
      expect(toastMocks.success).toHaveBeenCalledWith("Imported 去水印");
    });
  });

  it("有规则时保存为常用", async () => {
    const user = userEvent.setup();
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));

    await user.click(screen.getByRole("button", { name: "Save as favorite" }));
    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "我的常用");
    await user.click(screen.getByRole("button", { name: "Save" }));

    await vi.waitFor(() => {
      expect(saveFavoriteMock).toHaveBeenCalledWith("我的常用", expect.any(Array), false);
    });
    await vi.waitFor(() => {
      expect(toastMocks.success).toHaveBeenCalledWith("Saved as favorite");
    });
  });

  it("重名保存时确认覆盖", async () => {
    const user = userEvent.setup();
    listFavoritesMock.mockImplementation(() => ({
      result: async () => ({
        status: "ok",
        data: [{ name: "去水印", ruleCount: 1, savedAt: "2026-01-02T03:04:05+00:00" }],
      }),
    }));
    listFavoriteDetailsMock.mockImplementation(() => ({
      result: async () => ({ status: "ok", data: [] }),
    }));
    render(Page);
    await vi.waitFor(() => {
      expect(onDragDropEventMock).toHaveBeenCalled();
    });
    // 等常用元数据落态，避免保存时重名判断读到空列表
    await vi.waitFor(() => {
      expect(listFavoritesMock).toHaveBeenCalled();
    });
    await new Promise((resolve) => setTimeout(resolve, 50));

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));

    await user.click(screen.getByRole("button", { name: "Save as favorite" }));
    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "去水印");
    await user.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Name already exists")).not.toBeNull();
    expect(saveFavoriteMock).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Overwrite" }));
    await vi.waitFor(() => {
      expect(saveFavoriteMock).toHaveBeenCalledWith("去水印", expect.any(Array), true);
    });
  });
});
