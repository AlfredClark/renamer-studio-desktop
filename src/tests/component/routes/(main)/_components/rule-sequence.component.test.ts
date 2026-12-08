import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import RuleSequence from "../../../../../routes/(main)/_components/rule-sequence.svelte";
import type { RenameRule } from "#libs/rename/types";

// bits-ui 下拉在 jsdom 下缺失浏览器 API，就地补齐。
if (!Element.prototype.hasPointerCapture) {
  Element.prototype.hasPointerCapture = () => false;
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
}
if (!Element.prototype.scrollIntoView) {
  Element.prototype.scrollIntoView = () => {};
}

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

// 左栏规则序列：添加分发类型、开关/排序/删除回调透传。

const replaceRule: RenameRule = {
  id: "r1",
  enabled: true,
  type: "replace",
  find: "a",
  replaceWith: "b",
  useRegex: false,
  matchCase: false,
};

const caseRule: RenameRule = { id: "r2", enabled: false, type: "case", mode: "upper" };

afterEach(() => {
  cleanup();
  // bits-ui 弹窗打开时给 body 加滚动锁定样式，卸载后手动清理，避免泄漏拦截后续点击。
  document.body.removeAttribute("style");
});

describe("规则序列", () => {
  it("空时展示标题与添加下拉，选中后分发类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });

    expect(screen.getByText("Operation sequence")).not.toBeNull();
    expect(screen.getByText("No rules yet, add one above")).not.toBeNull();

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    // 浮层内按钮可访问名计算不可靠，按文本匹配（同字体选择器测试）。
    await user.click(await screen.findByText("Find & replace"));
    expect(onAdd).toHaveBeenCalledWith("replace");
  });

  it("开关切换回传整条规则", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    render(RuleSequence, {
      props: { rules: [replaceRule], onAdd: vi.fn(), onUpdate, onRemove: vi.fn(), onMove: vi.fn() },
    });

    await user.click(screen.getAllByRole("switch")[0]);
    expect(onUpdate).toHaveBeenCalledWith({ ...replaceRule, enabled: false });
  });

  it("首条上移禁用、首条下移与末条上移回传方向", async () => {
    const user = userEvent.setup();
    const onMove = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [replaceRule, caseRule],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove,
      },
    });

    const upButtons = screen.getAllByRole("button", { name: "Move up" });
    expect(upButtons[0] as HTMLButtonElement).toHaveProperty("disabled", true);
    await user.click(upButtons[1]);
    expect(onMove).toHaveBeenCalledWith("r2", -1);

    const downButtons = screen.getAllByRole("button", { name: "Move down" });
    expect(downButtons[1] as HTMLButtonElement).toHaveProperty("disabled", true);
    await user.click(downButtons[0]);
    expect(onMove).toHaveBeenCalledWith("r1", 1);
  });

  it("删除按钮回传标识", async () => {
    const user = userEvent.setup();
    const onRemove = vi.fn();
    render(RuleSequence, {
      props: { rules: [replaceRule], onAdd: vi.fn(), onUpdate: vi.fn(), onRemove, onMove: vi.fn() },
    });

    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(onRemove).toHaveBeenCalledWith("r1");
  });
});
