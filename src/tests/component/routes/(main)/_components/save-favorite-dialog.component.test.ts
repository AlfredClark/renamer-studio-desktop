import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import SaveFavoriteDialog from "../../../../../routes/(main)/_components/save-favorite-dialog.svelte";

// bits-ui 对话框在 jsdom 下缺失浏览器 API，就地补齐。
if (!Element.prototype.hasPointerCapture) {
  Element.prototype.hasPointerCapture = () => false;
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
}
if (!Element.prototype.scrollIntoView) {
  Element.prototype.scrollIntoView = () => {};
}

// 保存为常用弹窗：输入校验、重名覆盖确认、正常保存回调。

afterEach(() => {
  cleanup();
  document.body.removeAttribute("style");
});

describe("保存为常用弹窗", () => {
  it("空名称提示且不回调", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    render(SaveFavoriteDialog, { props: { open: true, existingNames: [], onSave } });

    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Name is required")).not.toBeNull();
    expect(onSave).not.toHaveBeenCalled();
  });

  it("超长名称提示且不回调", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    render(SaveFavoriteDialog, { props: { open: true, existingNames: [], onSave } });

    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "名".repeat(51));
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Name is too long (max 50 characters)")).not.toBeNull();
    expect(onSave).not.toHaveBeenCalled();
  });

  it("新名称去空格后保存", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    render(SaveFavoriteDialog, { props: { open: true, existingNames: ["已有"], onSave } });

    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "  新常用  ");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(onSave).toHaveBeenCalledWith("新常用", false);
  });

  it("重名进入覆盖确认，确认后带覆盖标记回调", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    render(SaveFavoriteDialog, { props: { open: true, existingNames: ["去水印"], onSave } });

    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "去水印");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Name already exists")).not.toBeNull();
    expect(onSave).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Overwrite" }));
    expect(onSave).toHaveBeenCalledWith("去水印", true);
  });

  it("覆盖确认页返回后不回调", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn();
    render(SaveFavoriteDialog, { props: { open: true, existingNames: ["去水印"], onSave } });

    await user.type(screen.getByPlaceholderText("e.g. Watermark cleanup"), "去水印");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Name already exists")).not.toBeNull();

    // 返回按钮：覆盖确认行内的取消
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onSave).not.toHaveBeenCalled();
  });
});
