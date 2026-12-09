import { afterEach, describe, expect, it, vi } from "vitest";
import { createPreviewClient } from "#libs/rename/preview-client";
import type { FileItem, PreviewReport, RenameRule } from "#libs/rename/types";

// 预览客户端单测：防抖合并、过期丢弃、失败分支；后端语义由 cargo test 覆盖。

const previewNamesMock = vi.hoisted(() => vi.fn());

vi.mock("#libs/commands", () => ({
  default: { previewNames: previewNamesMock },
  commands: { previewNames: previewNamesMock },
}));

function file(id: string, name: string): FileItem {
  return { id, dir: "/tmp", name, addedIndex: 0 };
}

function rule(): RenameRule {
  return {
    id: "r",
    enabled: true,
    type: "plain-replace",
    find: "a",
    replaceWith: "b",
    matchCase: false,
  };
}

function reportFor(files: FileItem[]): PreviewReport {
  return {
    rows: files.map((file) => ({
      id: file.id,
      original: file.name,
      preview: `new_${file.name}`,
      conflicts: [],
    })),
    ruleValidity: [],
  };
}

function okResult(files: FileItem[]): { status: "ok"; data: PreviewReport } {
  return { status: "ok", data: reportFor(files) };
}

/** 真定时小睡：防抖用真时间，避免假时钟与 IPC promise 交织 */
function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

afterEach(() => {
  vi.clearAllMocks();
});

describe("预览客户端", () => {
  it("快速连续请求合并为一次调用，取最后快照", async () => {
    previewNamesMock.mockImplementation((files: FileItem[]) => ({
      result: async () => okResult(files),
    }));
    const onReport = vi.fn();
    const { request } = createPreviewClient({ onReport, onError: vi.fn() }, 10);

    request([file("1", "a.txt")], [rule()]);
    request([file("1", "a.txt"), file("2", "b.txt")], [rule()]);
    request([file("1", "a.txt"), file("2", "b.txt"), file("3", "c.txt")], [rule()]);
    await sleep(60);

    expect(previewNamesMock).toHaveBeenCalledTimes(1);
    expect(previewNamesMock.mock.calls[0][0]).toHaveLength(3);
    expect(onReport).toHaveBeenCalledTimes(1);
  });

  it("过期响应直接丢弃，只结算最新", async () => {
    let releaseFirst: (() => void) | undefined;
    const firstGate = new Promise<void>((resolve) => {
      releaseFirst = resolve;
    });
    previewNamesMock.mockImplementationOnce(() => ({
      result: async () => {
        await firstGate;
        return okResult([file("1", "slow.txt")]);
      },
    }));
    previewNamesMock.mockImplementation((files: FileItem[]) => ({
      result: () => Promise.resolve(okResult(files)),
    }));
    const onReport = vi.fn();
    const { request } = createPreviewClient({ onReport, onError: vi.fn() }, 5);

    request([file("1", "slow.txt")], [rule()]);
    await sleep(20);
    request([file("1", "fast.txt")], [rule()]);
    await sleep(40);
    expect(onReport).toHaveBeenCalledTimes(1);
    expect(onReport.mock.calls[0][0].rows[0].original).toBe("fast.txt");

    releaseFirst?.();
    await sleep(20);
    expect(onReport).toHaveBeenCalledTimes(1);
  });

  it("失败走 onError，不抛错", async () => {
    const failure = { kind: "Internal", message: "boom" };
    previewNamesMock.mockReturnValue({
      result: async () => ({ status: "error", error: failure }),
    });
    const onReport = vi.fn();
    const onError = vi.fn();
    const { request } = createPreviewClient({ onReport, onError }, 5);

    request([file("1", "a.txt")], [rule()]);
    await sleep(40);

    expect(onReport).not.toHaveBeenCalled();
    expect(onError).toHaveBeenCalledWith(failure);
  });

  it("卸载后挂起请求不再结算", async () => {
    previewNamesMock.mockImplementation((files: FileItem[]) => ({
      result: async () => okResult(files),
    }));
    const onReport = vi.fn();
    const client = createPreviewClient({ onReport, onError: vi.fn() }, 20);

    client.request([file("1", "a.txt")], [rule()]);
    client.dispose();
    await sleep(60);

    expect(previewNamesMock).not.toHaveBeenCalled();
    expect(onReport).not.toHaveBeenCalled();
  });
});
