import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import Page from "../../../../../routes/(main)/favorites/+page.svelte";
import type { Favorite } from "#libs/commands/types";

// 常用页：列表选择、编辑脏标记、保存、切换拦截、刷新；hook 与命令整体替身。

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

const favoritesStateMock = vi.hoisted(() => ({
  metas: null as { name: string; ruleCount: number; savedAt: string }[] | null,
  details: null as Favorite[] | null,
  failed: false,
}));
const loadFavoritesMock = vi.hoisted(() => vi.fn());
const refreshFavoritesMock = vi.hoisted(() => vi.fn());
const toastMocks = vi.hoisted(() => ({ error: vi.fn(), success: vi.fn() }));
const validateRulesMock = vi.hoisted(() => vi.fn());
const saveFavoriteMock = vi.hoisted(() => vi.fn());
const deleteFavoriteMock = vi.hoisted(() => vi.fn());

vi.mock("#libs/hooks/favorites.svelte", () => ({
  favoriteState: favoritesStateMock,
  loadFavorites: loadFavoritesMock,
  refreshFavorites: refreshFavoritesMock,
  deleteFavorite: deleteFavoriteMock,
  findFavorite: (name: string) => favoritesStateMock.details?.find((item) => item.name === name),
}));

vi.mock("#libs/utils/toast", () => ({ toast: toastMocks }));

vi.mock("#libs/commands", () => ({
  default: {
    validateRules: validateRulesMock,
    saveFavorite: saveFavoriteMock,
    deleteFavorite: deleteFavoriteMock,
  },
  commands: {
    validateRules: validateRulesMock,
    saveFavorite: saveFavoriteMock,
    deleteFavorite: deleteFavoriteMock,
  },
}));

function favorite(): Favorite {
  return {
    name: "去水印",
    savedAt: "2026-01-02T03:04:05+00:00",
    rules: [
      {
        id: "r1",
        enabled: true,
        type: "plain-replace",
        find: "a",
        replaceWith: "b",
        matchCase: false,
      },
    ],
  };
}

function mockValidateOk(): void {
  validateRulesMock.mockImplementation((rules: { id: string }[]) => ({
    result: async () => ({
      status: "ok",
      data: rules.map((rule) => ({ id: rule.id, valid: true, unsupportedReplacement: false })),
    }),
  }));
}

beforeEach(() => {
  vi.clearAllMocks();
  favoritesStateMock.metas = null;
  favoritesStateMock.details = null;
  favoritesStateMock.failed = false;
  loadFavoritesMock.mockResolvedValue(undefined);
  refreshFavoritesMock.mockResolvedValue(true);
  mockValidateOk();
  saveFavoriteMock.mockImplementation(() => ({
    result: async () => ({ status: "ok", data: { name: "去水印", overwritten: true } }),
  }));
  deleteFavoriteMock.mockResolvedValue(true);
});

afterEach(() => {
  cleanup();
  localStorage.clear();
  document.body.removeAttribute("style");
});

describe("常用页", () => {
  it("加载中展示占位", () => {
    render(Page);

    expect(screen.getByText("Favorite operations")).not.toBeNull();
    expect(screen.getByText("Loading…")).not.toBeNull();
  });

  it("失败展示错误与重试", async () => {
    const user = userEvent.setup();
    favoritesStateMock.failed = true;
    render(Page);

    expect(screen.getByText("Failed to load favorites")).not.toBeNull();
    await user.click(screen.getAllByRole("button", { name: "Refresh" })[0]);
    expect(refreshFavoritesMock).toHaveBeenCalledOnce();
  });

  it("空时展示空态", () => {
    favoritesStateMock.details = [];
    favoritesStateMock.metas = [];
    render(Page);

    expect(screen.getByText("No favorites yet")).not.toBeNull();
  });

  it("自动选中首个并载入编辑器", async () => {
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    render(Page);

    // 左栏列表与右栏编辑器同时出现
    expect(await screen.findByText("去水印")).not.toBeNull();
    expect(screen.getByDisplayValue("a")).not.toBeNull();
    expect(validateRulesMock).toHaveBeenCalled();
  });

  it("编辑后保存按钮可用，保存成功刷新", async () => {
    const user = userEvent.setup();
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    render(Page);

    const saveButton = await screen.findByRole("button", { name: "Save" });
    expect(saveButton as HTMLButtonElement).toHaveProperty("disabled", true);

    await user.clear(screen.getByDisplayValue("a"));
    await user.type(screen.getByPlaceholderText("Text to find"), "x");
    expect(
      (await screen.findByRole("button", { name: "Save" })) as HTMLButtonElement,
    ).toHaveProperty("disabled", false);

    await user.click(screen.getByRole("button", { name: "Save" }));
    await vi.waitFor(() => {
      expect(saveFavoriteMock).toHaveBeenCalledWith(
        "去水印",
        expect.arrayContaining([expect.objectContaining({ find: "x" })]),
        true,
      );
    });
    await vi.waitFor(() => {
      expect(toastMocks.success).toHaveBeenCalledWith("Saved as favorite");
    });
    // 保存后恢复干净态，按钮重新禁用
    await vi.waitFor(() => {
      expect(screen.getByRole("button", { name: "Save" }) as HTMLButtonElement).toHaveProperty(
        "disabled",
        true,
      );
    });
  });

  it("非法规则禁用保存", async () => {
    const user = userEvent.setup();
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    validateRulesMock.mockImplementation(() => ({
      result: async () => ({
        status: "ok",
        data: [{ id: "r1", valid: false, unsupportedReplacement: false }],
      }),
    }));
    render(Page);

    await user.clear(await screen.findByDisplayValue("a"));
    await user.type(screen.getByPlaceholderText("Text to find"), "x");
    expect(await screen.findByText("Invalid expression, rule skipped")).not.toBeNull();
    expect(screen.getByRole("button", { name: "Save" }) as HTMLButtonElement).toHaveProperty(
      "disabled",
      true,
    );
  });

  it("有未保存修改时切换选中先确认", async () => {
    const user = userEvent.setup();
    const second: Favorite = {
      name: "第二个",
      savedAt: "2026-01-03T03:04:05+00:00",
      rules: [],
    };
    favoritesStateMock.details = [favorite(), second];
    favoritesStateMock.metas = [
      { name: "去水印", ruleCount: 1, savedAt: "2026-01-02T03:04:05+00:00" },
      { name: "第二个", ruleCount: 0, savedAt: second.savedAt },
    ];
    render(Page);

    await user.clear(await screen.findByDisplayValue("a"));
    await user.type(screen.getByPlaceholderText("Text to find"), "x");

    await user.click(screen.getByText("第二个")); // 文本点击冒泡到列表按钮
    expect(await screen.findByText("Unsaved changes")).not.toBeNull();

    // 确认切换：编辑器换成第二个（空规则）
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Discard and switch" }));
    expect(screen.queryByDisplayValue("x")).toBeNull();
    expect(screen.getByText("No rules yet, add one above")).not.toBeNull();
  });

  it("刷新失败提示", async () => {
    const user = userEvent.setup();
    favoritesStateMock.details = [];
    favoritesStateMock.metas = [];
    refreshFavoritesMock.mockResolvedValue(false);
    render(Page);

    await user.click(screen.getByRole("button", { name: "Refresh" }));
    await vi.waitFor(() => {
      expect(toastMocks.error).toHaveBeenCalledWith("Failed to load favorites");
    });
  });

  it("删除需确认，确认后删除并清空选中", async () => {
    const user = userEvent.setup();
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    render(Page);
    await screen.findByText("去水印");

    await user.click(screen.getByRole("button", { name: "Delete 去水印" }));
    expect(await screen.findByText("Delete favorite")).not.toBeNull();

    const dialog = screen.getByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Delete" }));
    await vi.waitFor(() => {
      expect(deleteFavoriteMock).toHaveBeenCalledWith("去水印");
    });
    await vi.waitFor(() => {
      expect(toastMocks.success).toHaveBeenCalledWith("Deleted 去水印");
    });
    // 选中被清空，回到空提示
    expect(await screen.findByText("Select a favorite on the left")).not.toBeNull();
  });

  it("删除确认框取消时不删除", async () => {
    const user = userEvent.setup();
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    render(Page);
    await screen.findByText("去水印");

    await user.click(screen.getByRole("button", { name: "Delete 去水印" }));
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(deleteFavoriteMock).not.toHaveBeenCalled();
    expect(toastMocks.success).not.toHaveBeenCalled();
  });

  it("删除失败提示", async () => {
    const user = userEvent.setup();
    deleteFavoriteMock.mockResolvedValue(false);
    const fav = favorite();
    favoritesStateMock.details = [fav];
    favoritesStateMock.metas = [{ name: fav.name, ruleCount: 1, savedAt: fav.savedAt }];
    render(Page);
    await screen.findByText("去水印");

    await user.click(screen.getByRole("button", { name: "Delete 去水印" }));
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Delete" }));
    await vi.waitFor(() => {
      expect(toastMocks.error).toHaveBeenCalledWith("Failed to delete, please retry");
    });
  });
});
