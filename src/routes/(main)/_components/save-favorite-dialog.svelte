<script lang="ts">
  // 保存为常用弹窗：名称输入 + 校验 + 重名覆盖确认；确认后经回调交由页面调命令写盘。
  import { Button } from "#components/shadcn-svelte/button";
  import {
    Content as DialogContent,
    Description as DialogDescription,
    Footer as DialogFooter,
    Header as DialogHeader,
    Root as DialogRoot,
    Title as DialogTitle,
  } from "#components/shadcn-svelte/dialog";
  import { Input } from "#components/shadcn-svelte/input";
  import { m } from "#libs/i18n/paraglide/messages";

  /** 名称最大字符数（按 Unicode 标量值计，与后端一致） */
  const MAX_NAME_CHARS = 50;

  interface Props {
    open: boolean;
    /** 已有常用名：命中即进入覆盖确认 */
    existingNames: string[];
    onSave: (name: string, overwrite: boolean) => unknown;
  }

  let { open = $bindable(), existingNames, onSave }: Props = $props();

  /** 输入的名称 */
  let name = $state("");
  /** 校验错误 */
  let error = $state<string | null>(null);
  /** 是否处于覆盖确认态 */
  let confirmOverwrite = $state(false);

  /** 打开时重置三态 */
  $effect(() => {
    if (open) {
      name = "";
      error = null;
      confirmOverwrite = false;
    }
  });

  /** 去空格后的名称 */
  function trimmedName(): string {
    return name.trim();
  }

  /** 提交：校验 → 重名进覆盖确认 → 回调保存 */
  function handleSubmit(): void {
    const trimmed = trimmedName();
    if (trimmed === "") {
      error = m.rename_save_name_empty();
      return;
    }
    if ([...trimmed].length > MAX_NAME_CHARS) {
      error = m.rename_save_name_too_long();
      return;
    }
    error = null;
    if (existingNames.includes(trimmed)) {
      confirmOverwrite = true;
      return;
    }
    open = false;
    onSave(trimmed, false);
  }

  /** 确认覆盖：直接回调保存 */
  function handleOverwrite(): void {
    open = false;
    onSave(trimmedName(), true);
  }
</script>

<DialogRoot bind:open>
  <DialogContent>
    <DialogHeader>
      <DialogTitle>{m.rename_save_title()}</DialogTitle>
      <DialogDescription>{m.rename_save_description()}</DialogDescription>
    </DialogHeader>
    {#if confirmOverwrite}
      <p class="text-sm text-destructive">{m.rename_save_exists_name()}</p>
      <div class="flex justify-end gap-2">
        <Button variant="outline" size="sm" onclick={() => (confirmOverwrite = false)}>
          {m.rename_save_cancel()}
        </Button>
        <Button variant="default" size="sm" onclick={handleOverwrite}>
          {m.rename_save_overwrite()}
        </Button>
      </div>
    {:else}
      <Input
        value={name}
        oninput={(event) => {
          name = event.currentTarget.value;
          error = null;
        }}
        onkeydown={(event) => {
          if (event.key === "Enter") {
            handleSubmit();
          }
        }}
        placeholder={m.rename_save_name_placeholder()}
        aria-label={m.rename_save_title()}
      />
      {#if error !== null}
        <p class="text-xs text-destructive">{error}</p>
      {/if}
      <DialogFooter>
        <Button variant="outline" size="sm" onclick={() => (open = false)}>
          {m.rename_save_cancel()}
        </Button>
        <Button variant="default" size="sm" onclick={handleSubmit}>
          {m.rename_save_confirm()}
        </Button>
      </DialogFooter>
    {/if}
  </DialogContent>
</DialogRoot>
