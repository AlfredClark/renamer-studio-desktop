import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import RuleSequence from "../../../../../routes/(main)/_components/rule-sequence.svelte";
import type { FavoriteMeta } from "#libs/commands/types";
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

// 左栏规则序列：分组下拉分发类型、开关/排序/删除回调透传。

const plainRule: RenameRule = {
  id: "r1",
  enabled: true,
  type: "plain-replace",
  find: "a",
  replaceWith: "b",
  matchCase: false,
};

const regexRule: RenameRule = {
  id: "r2",
  enabled: false,
  type: "regex-replace",
  find: "\\d+",
  replaceWith: "#",
  matchCase: false,
};

afterEach(() => {
  cleanup();
  // bits-ui 弹窗打开时给 body 加滚动锁定样式，卸载后手动清理，避免泄漏拦截后续点击。
  document.body.removeAttribute("style");
});

describe("规则序列", () => {
  it("空时展示标题与分组下拉，选中操作后分发类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Operation sequence")).not.toBeNull();
    expect(screen.getByText("No rules yet, add one above")).not.toBeNull();

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    // 浮层内按钮可访问名计算不可靠，按文本匹配（同字体选择器测试）；无默认展开，悬停分组后浮出二级菜单。
    expect(await screen.findByText("Find & replace")).not.toBeNull();
    expect(screen.queryByText("Plain find")).toBeNull();
    const group = screen.getByText("Find & replace").closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Plain find"));
    expect(onAdd).toHaveBeenCalledWith("plain-replace");
  });

  it("点击分组展开二级菜单，可选中正则查找", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    expect(await screen.findByText("Find & replace")).not.toBeNull();
    expect(screen.queryByText("Regex find")).toBeNull();
    const group = screen.getByText("Find & replace").closest("button");
    expect(group).not.toBeNull();
    await user.click(group as HTMLButtonElement);
    await user.click(await screen.findByText("Regex find"));
    expect(onAdd).toHaveBeenCalledWith("regex-replace");
  });

  it("右方向键展开分组二级菜单", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    expect(group).not.toBeNull();
    (group as HTMLButtonElement).focus();
    await user.keyboard("{ArrowRight}");
    await user.click(await screen.findByText("Plain find"));
    expect(onAdd).toHaveBeenCalledWith("plain-replace");
  });

  it("悬停添加字符分组，三个操作分别回传类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Add text")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Add prefix"));
    expect(onAdd).toHaveBeenCalledWith("add-prefix");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup = (await screen.findByText("Add text")).closest("button");
    await user.hover(regroup as HTMLButtonElement);
    await user.click(await screen.findByText("Add suffix"));
    expect(onAdd).toHaveBeenCalledWith("add-suffix");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup2 = (await screen.findByText("Add text")).closest("button");
    await user.hover(regroup2 as HTMLButtonElement);
    await user.click(await screen.findByText("Insert text"));
    expect(onAdd).toHaveBeenCalledWith("insert-text");
  });

  it("悬停序号编号分组，三个操作分别回传类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Serial numbers")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Insert serial number"));
    expect(onAdd).toHaveBeenCalledWith("serial-number");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(regroup as HTMLButtonElement);
    await user.click(await screen.findByText("Replace with serial"));
    expect(onAdd).toHaveBeenCalledWith("serial-replace");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup2 = (await screen.findByText("Serial numbers")).closest("button");
    await user.hover(regroup2 as HTMLButtonElement);
    await user.click(await screen.findByText("Pad serial numbers"));
    expect(onAdd).toHaveBeenCalledWith("serial-pad");
  });

  it("插入字符表单回传位置与文本", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const insertRule: RenameRule = {
      id: "r3",
      enabled: true,
      type: "insert-text",
      position: -1,
      text: "",
    };
    render(RuleSequence, {
      props: {
        rules: [insertRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Position")).not.toBeNull();
    expect(
      screen.getByText("0 is start, -1 is end, out-of-range values clamp to the edge"),
    ).not.toBeNull();
    await user.clear(screen.getByRole("spinbutton"));
    await user.type(screen.getByRole("spinbutton"), "2");
    expect(onUpdate).toHaveBeenCalledWith({ ...insertRule, position: 2 });
  });

  it("序号表单回传格式与起步参数", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const serialRule: RenameRule = {
      id: "s1",
      enabled: true,
      type: "serial-number",
      format: "#N",
      start: 0,
      step: 1,
      digits: 3,
      position: 0,
    };
    render(RuleSequence, {
      props: {
        rules: [serialRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Format")).not.toBeNull();
    expect(screen.getByText("Start")).not.toBeNull();
    expect(screen.getByText("Step")).not.toBeNull();
    expect(screen.getByText("Digits")).not.toBeNull();
    await user.type(screen.getByLabelText("Format"), "No.");
    expect(onUpdate).toHaveBeenCalledWith({ ...serialRule, format: "#NNo." });
  });

  it("替换为序号表单回传格式", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const replaceRule: RenameRule = {
      id: "s2",
      enabled: true,
      type: "serial-replace",
      format: "#N",
      start: 0,
      step: 1,
      digits: 3,
    };
    render(RuleSequence, {
      props: {
        rules: [replaceRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Format")).not.toBeNull();
    await user.type(screen.getByLabelText("Format"), "-end");
    expect(onUpdate).toHaveBeenCalledWith({ ...replaceRule, format: "#N-end" });
  });

  it("序号补齐表单切换目标并回传位数", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const padRule: RenameRule = {
      id: "s3",
      enabled: true,
      type: "serial-pad",
      target: "trailing",
      digits: 2,
    };
    render(RuleSequence, {
      props: {
        rules: [padRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Target digits")).not.toBeNull();
    await user.click(screen.getByRole("button", { name: "Leading digits" }));
    expect(onUpdate).toHaveBeenCalledWith({ ...padRule, target: "leading" });
  });

  it("悬停删除裁剪分组，四个操作分别回传类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Remove & trim")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Find & delete"));
    expect(onAdd).toHaveBeenCalledWith("find-delete");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup = (await screen.findByText("Remove & trim")).closest("button");
    await user.hover(regroup as HTMLButtonElement);
    await user.click(await screen.findByText("Delete range"));
    expect(onAdd).toHaveBeenCalledWith("range-delete");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup2 = (await screen.findByText("Remove & trim")).closest("button");
    await user.hover(regroup2 as HTMLButtonElement);
    await user.click(await screen.findByText("Keep range"));
    expect(onAdd).toHaveBeenCalledWith("range-keep");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup3 = (await screen.findByText("Remove & trim")).closest("button");
    await user.hover(regroup3 as HTMLButtonElement);
    await user.click(await screen.findByText("Delete by type"));
    expect(onAdd).toHaveBeenCalledWith("type-delete");
  });

  it("查找删除表单回传内容", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const deleteRule: RenameRule = {
      id: "d1",
      enabled: true,
      type: "find-delete",
      mode: "text",
      content: "",
      matchCase: false,
    };
    render(RuleSequence, {
      props: {
        rules: [deleteRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Mode")).not.toBeNull();
    await user.click(screen.getByRole("button", { name: "Regex" }));
    expect(onUpdate).toHaveBeenCalledWith({ ...deleteRule, mode: "regex" });
  });

  it("区间删除表单展示原序提示", async () => {
    const onUpdate = vi.fn();
    const rangeRule: RenameRule = {
      id: "d2",
      enabled: true,
      type: "range-delete",
      start: 0,
      end: 0,
    };
    render(RuleSequence, {
      props: {
        rules: [rangeRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(
      screen.getByText("0 is start, -1 is end, wrapped ranges keep original order"),
    ).not.toBeNull();
  });

  it("类型删除表单切换字符类别", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const typeRule: RenameRule = {
      id: "d3",
      enabled: true,
      type: "type-delete",
      digits: false,
      letters: false,
      whitespace: false,
      symbols: false,
      chinese: false,
    };
    render(RuleSequence, {
      props: {
        rules: [typeRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("switch", { name: "Digits" }));
    expect(onUpdate).toHaveBeenCalledWith({ ...typeRule, digits: true });
  });

  it("悬停字符转换分组，四个操作分别回传类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Text conversion")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Simplified-Traditional conversion"));
    expect(onAdd).toHaveBeenCalledWith("chinese-convert");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup = (await screen.findByText("Text conversion")).closest("button");
    await user.hover(regroup as HTMLButtonElement);
    await user.click(await screen.findByText("Case conversion"));
    expect(onAdd).toHaveBeenCalledWith("case-convert");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup2 = (await screen.findByText("Text conversion")).closest("button");
    await user.hover(regroup2 as HTMLButtonElement);
    await user.click(await screen.findByText("Full-half width conversion"));
    expect(onAdd).toHaveBeenCalledWith("width-convert");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup3 = (await screen.findByText("Text conversion")).closest("button");
    await user.hover(regroup3 as HTMLButtonElement);
    await user.click(await screen.findByText("Chinese to pinyin"));
    expect(onAdd).toHaveBeenCalledWith("pinyin-convert");
  });

  it("悬停动态数值分组，两个操作分别回传类型", async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd,
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Dynamic values")).closest("button");
    expect(group).not.toBeNull();
    await user.hover(group as HTMLButtonElement);
    await user.click(await screen.findByText("Insert dynamic value"));
    expect(onAdd).toHaveBeenCalledWith("insert-dynamic");

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const regroup = (await screen.findByText("Dynamic values")).closest("button");
    await user.hover(regroup as HTMLButtonElement);
    await user.click(await screen.findByText("Replace with dynamic value"));
    expect(onAdd).toHaveBeenCalledWith("replace-dynamic");
  });

  it("动态模板表单回传模板、预设插入与位置", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const dynamicRule: RenameRule = {
      id: "d1",
      enabled: true,
      type: "insert-dynamic",
      template: "{now}",
      position: -1,
    };
    render(RuleSequence, {
      props: {
        rules: [dynamicRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Template")).not.toBeNull();
    const templateInput = screen.getByPlaceholderText(
      "e.g. {now:%Y%m%d}_{size}",
    ) as HTMLInputElement;
    // 预设按钮在光标处插入：先置光标到末尾再点
    templateInput.focus();
    templateInput.setSelectionRange(templateInput.value.length, templateInput.value.length);
    await user.click(screen.getByRole("button", { name: "{size}" }));
    expect(onUpdate).toHaveBeenCalledWith({ ...dynamicRule, template: "{now}{size}" });
    await user.clear(templateInput);
    await user.type(templateInput, "v2-");
    expect(onUpdate).toHaveBeenCalledWith({ ...dynamicRule, template: "v2-" });
    await user.clear(screen.getByRole("spinbutton"));
    await user.type(screen.getByRole("spinbutton"), "0");
    expect(onUpdate).toHaveBeenCalledWith({ ...dynamicRule, position: 0 });
  });

  it("动态模板非法时展示模板非法提示", () => {
    const dynamicRule: RenameRule = {
      id: "d2",
      enabled: true,
      type: "replace-dynamic",
      template: "{unknown}",
    };
    render(RuleSequence, {
      props: {
        rules: [dynamicRule],
        validity: [{ id: "d2", valid: false, unsupportedReplacement: false }],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Unknown placeholder in template, rule skipped")).not.toBeNull();
  });

  it("简繁转换表单切换方向", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const convertRule: RenameRule = {
      id: "c1",
      enabled: true,
      type: "chinese-convert",
      direction: "to-traditional",
    };
    render(RuleSequence, {
      props: {
        rules: [convertRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Direction")).not.toBeNull();
    await user.click(screen.getByRole("button", { name: "Traditional to Simplified" }));
    expect(onUpdate).toHaveBeenCalledWith({ ...convertRule, direction: "to-simplified" });
  });

  it("大小写转换表单渲染模式下拉", () => {
    const caseRule: RenameRule = {
      id: "c2",
      enabled: true,
      type: "case-convert",
      mode: "lower",
    };
    render(RuleSequence, {
      props: {
        rules: [caseRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Mode")).not.toBeNull();
    // 触发器占满宽度并显示完整文案，而非原始值
    const trigger = screen.getByRole("combobox", { name: "Mode" });
    expect(trigger.className).toContain("w-full");
    expect(trigger.textContent).toContain("Lowercase");
  });

  it("拼音转换表单回传分隔符", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    const pinyinRule: RenameRule = {
      id: "c3",
      enabled: true,
      type: "pinyin-convert",
      format: "lower",
      separator: "",
    };
    render(RuleSequence, {
      props: {
        rules: [pinyinRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Format")).not.toBeNull();
    // 触发器占满宽度并显示完整文案，而非原始值
    const formatTrigger = screen.getByRole("combobox", { name: "Format" });
    expect(formatTrigger.className).toContain("w-full");
    expect(formatTrigger.textContent).toContain("All lowercase");
    await user.type(screen.getByLabelText("Separator"), "-");
    expect(onUpdate).toHaveBeenCalledWith({ ...pinyinRule, separator: "-" });
  });

  it("开关切换回传整条规则", async () => {
    const user = userEvent.setup();
    const onUpdate = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate,
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getAllByRole("switch")[0]);
    expect(onUpdate).toHaveBeenCalledWith({ ...plainRule, enabled: false });
  });

  it("首条上移禁用、首条下移与末条上移回传方向", async () => {
    const user = userEvent.setup();
    const onMove = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [plainRule, regexRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove,
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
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
      props: {
        rules: [plainRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove,
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(onRemove).toHaveBeenCalledWith("r1");
  });

  it("后端标非法时展示表达式非法提示", async () => {
    render(RuleSequence, {
      props: {
        rules: [regexRule],
        validity: [{ id: "r2", valid: false, unsupportedReplacement: false }],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(screen.getByText("Invalid expression, rule skipped")).not.toBeNull();
  });

  it("替换串含不支持写法时展示替换符提示", async () => {
    render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [{ id: "r1", valid: true, unsupportedReplacement: true }],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        favorites: [],
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    expect(
      screen.getByText("Replacement contains placeholders the engine does not support"),
    ).not.toBeNull();
  });

  it("有规则时显示保存与清空，清空回传", async () => {
    const user = userEvent.setup();
    const onClearAll = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        onRequestSave: vi.fn(),
        onClearAll,
      },
    });

    await user.click(screen.getByRole("button", { name: "Clear rules" }));
    expect(onClearAll).toHaveBeenCalledOnce();
  });

  it("底部栏隐藏时不展示导入与保存入口", () => {
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        favorites: [{ name: "去水印", ruleCount: 1, savedAt: "2026-01-01T00:00:00+00:00" }],
        showFooter: false,
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });

    expect(screen.queryByRole("combobox", { name: "Import favorite" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Save as favorite" })).toBeNull();
  });

  it("编辑器保存按钮按可用态启用禁用并回传", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    const { unmount } = render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [],
        showFooter: false,
        title: "去水印",
        canSave: false,
        onSave,
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });

    expect(screen.getByText("去水印")).not.toBeNull();
    const disabled = screen.getByRole("button", { name: "Save" });
    expect(disabled as HTMLButtonElement).toHaveProperty("disabled", true);
    await user.click(disabled);
    expect(onSave).not.toHaveBeenCalled();
    unmount();

    render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [],
        showFooter: false,
        onSave,
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(onSave).toHaveBeenCalledOnce();
  });

  it("二级菜单可向左侧展开（右栏使用）", async () => {
    const user = userEvent.setup();
    const { unmount } = render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        submenuSide: "left",
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const group = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(group as HTMLButtonElement);
    const submenu = (await screen.findByText("Plain find")).closest("div[class*='absolute']");
    expect(submenu?.className).toContain("right-full");
    expect(submenu?.className).not.toContain("left-full");
    // 左侧展开时箭头在分组名左侧
    expect((group as HTMLButtonElement).children[0]?.tagName).toBe("svg");
    unmount();

    // 默认向右侧展开（首页左栏），箭头在分组名右侧
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Add operation" }));
    const groupRight = (await screen.findByText("Find & replace")).closest("button");
    await user.hover(groupRight as HTMLButtonElement);
    const submenuRight = (await screen.findByText("Plain find")).closest("div[class*='absolute']");
    expect(submenuRight?.className).toContain("left-full");
    expect((groupRight as HTMLButtonElement).children[0]?.tagName).toBe("SPAN");
  });

  it("空列表显示导入常用，下拉选中后回传名称", async () => {
    const user = userEvent.setup();
    const onImportFavorite = vi.fn();
    const favorites: FavoriteMeta[] = [
      { name: "去水印", ruleCount: 2, savedAt: "2026-01-01T00:00:00+00:00" },
    ];
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        favorites,
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        onImportFavorite,
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Import favorite" }));
    await user.click(await screen.findByText("去水印"));
    expect(onImportFavorite).toHaveBeenCalledWith("去水印");
  });

  it("导入按钮居中且宽度受限，下拉框宽度不受影响", () => {
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        favorites: [{ name: "去水印", ruleCount: 1, savedAt: "2026-01-01T00:00:00+00:00" }],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        onImportFavorite: vi.fn(),
        onRequestSave: vi.fn(),
      },
    });

    const trigger = screen.getByRole("combobox", { name: "Import favorite" });
    expect(trigger.className).toContain("max-w-64");
    expect(trigger.closest("div.flex")?.className).toContain("justify-center");
  });

  it("空列表且无常用时展示空态", async () => {
    const user = userEvent.setup();
    const onImportFavorite = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [],
        validity: [],
        favorites: [],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        onImportFavorite,
        onRequestSave: vi.fn(),
      },
    });

    await user.click(screen.getByRole("combobox", { name: "Import favorite" }));
    expect(await screen.findByText("No favorites available")).not.toBeNull();
    expect(onImportFavorite).not.toHaveBeenCalled();
  });

  it("有规则时显示保存为常用，点击回传请求", async () => {
    const user = userEvent.setup();
    const onRequestSave = vi.fn();
    render(RuleSequence, {
      props: {
        rules: [plainRule],
        validity: [],
        favorites: [{ name: "去水印", ruleCount: 1, savedAt: "2026-01-01T00:00:00+00:00" }],
        onAdd: vi.fn(),
        onUpdate: vi.fn(),
        onRemove: vi.fn(),
        onMove: vi.fn(),
        onImportFavorite: vi.fn(),
        onRequestSave,
      },
    });

    expect(screen.queryByRole("combobox", { name: "Import favorite" })).toBeNull();
    await user.click(screen.getByRole("button", { name: "Save as favorite" }));
    expect(onRequestSave).toHaveBeenCalledOnce();
  });
});
