<script lang="ts">
  // 左栏：标题 + 添加操作分组下拉 + 规则序列（滚动），增删排序经回调交由页面 state。
  // 下拉用受控 Popover（同字体选择器），保证 jsdom 可测与开关可预期；无默认展开，
  // 悬停或激活（点击 / 回车 / 右方向键）分组后在右侧浮出二级菜单。
  // 注意：打开时的自动聚焦不展开（此前 onfocus 展开会被自动聚焦误触发，表现为默认展开）。
  import { ChevronLeft, ChevronRight, Eraser, Import, Plus, Save } from "@lucide/svelte";
  import { Button } from "#components/shadcn-svelte/button";
  import {
    Content as PopoverContent,
    Root as PopoverRoot,
    Trigger as PopoverTrigger,
  } from "#components/shadcn-svelte/popover";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import { m } from "#libs/i18n/paraglide/messages";
  import { OPERATION_GROUPS, type OperationGroup } from "#libs/rename/operations";
  import type { FavoriteMeta } from "#libs/commands/types";
  import type { RenameRule, RenameRuleType, RuleValidity } from "#libs/rename/types";
  import RuleCard from "./rule-card.svelte";
  import { operationGroupName, ruleTypeName } from "./rule-names";

  interface Props {
    rules: RenameRule[];
    /** 后端给出的逐规则可用性 */
    validity: RuleValidity[];
    /** 常用操作元数据：导入下拉用，缺省空列表 */
    favorites?: FavoriteMeta[];
    /** 是否显示底部栏（导入 / 保存为常用），常用页编辑器隐藏 */
    showFooter?: boolean;
    /** 标题：缺省为操作序列 */
    title?: string;
    /** 保存按钮文案：缺省为保存 */
    saveLabel?: string;
    /** 保存按钮是否可用（脏且规则可用时） */
    canSave?: boolean;
    onAdd: (type: RenameRuleType) => void;
    onUpdate: (rule: RenameRule) => void;
    onRemove: (id: string) => void;
    onMove: (id: string, direction: -1 | 1) => void;
    /** 导入指定常用 */
    onImportFavorite?: (name: string) => void;
    /** 请求保存为常用（弹窗由调用方持有） */
    onRequestSave?: () => void;
    /** 清空全部规则 */
    onClearAll?: () => void;
    /** 保存当前编辑（常用页编辑器用） */
    onSave?: () => void;
    /** 二级菜单展开方向：右栏使用时传左侧，避免溢出视口 */
    submenuSide?: "left" | "right";
  }

  let {
    rules,
    validity,
    favorites = [],
    showFooter = true,
    title,
    saveLabel,
    canSave = true,
    onAdd,
    onUpdate,
    onRemove,
    onMove,
    onImportFavorite,
    onRequestSave,
    onClearAll,
    onSave,
    submenuSide = "right",
  }: Props = $props();

  /** 添加下拉开关：受控，选中后关闭 */
  let addOpen = $state(false);

  /** 当前展开的分组：无默认展开，悬停或激活分组时展开对应二级菜单 */
  let activeGroupId: OperationGroup["id"] | null = $state(null);

  /** 下拉关闭时重置展开态，下次打开无默认展开 */
  $effect(() => {
    if (!addOpen) {
      activeGroupId = null;
    }
  });

  function handleAdd(type: RenameRuleType): void {
    onAdd(type);
    addOpen = false;
    activeGroupId = null;
  }

  /** 二级菜单定位：左侧展开用 right-full，右侧展开用 left-full */
  const submenuPosition = $derived(submenuSide === "left" ? "right-full mr-2" : "left-full ml-2");

  /** 导入下拉开关：受控，选中后关闭 */
  let importOpen = $state(false);

  /** 导入指定常用并关闭下拉 */
  function handleImport(name: string): void {
    onImportFavorite?.(name);
    importOpen = false;
  }

  /** 清空全部规则 */
  function handleClearAll(): void {
    onClearAll?.();
  }

  /** 单个常用条目的规则数文案 */
  function favoriteCountText(count: number): string {
    return m.favorites_rule_count({ count });
  }
</script>

<div class="flex h-full min-h-0 flex-col">
  <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
    <h2 class="text-sm font-medium">{title ?? m.rename_rule_sequence()}</h2>
    <div class="flex shrink-0 items-center gap-2">
      {#if onSave}
        <Button variant="outline" size="sm" disabled={!canSave} onclick={onSave}>
          {saveLabel ?? m.rename_save_confirm()}
        </Button>
      {/if}
      <PopoverRoot bind:open={addOpen}>
        <PopoverTrigger>
          {#snippet child({ props })}
            <Button
              {...props}
              variant="outline"
              size="sm"
              class="w-32"
              role="combobox"
              aria-expanded={addOpen}
              aria-label={m.rename_add_operation()}
            >
              <Plus />{m.rename_add_operation()}
            </Button>
          {/snippet}
        </PopoverTrigger>
        <PopoverContent class="w-40 p-1" align="end">
          <div class="flex flex-col gap-1" role="menu">
            {#each OPERATION_GROUPS as group (group.id)}
              <div class="relative">
                <Button
                  variant={group.id === activeGroupId ? "secondary" : "ghost"}
                  size="sm"
                  class="w-full justify-between"
                  role="menuitem"
                  aria-expanded={group.id === activeGroupId}
                  aria-haspopup="true"
                  onmouseenter={() => (activeGroupId = group.id)}
                  onclick={() => (activeGroupId = group.id)}
                  onkeydown={(event) => {
                    if (event.key === "ArrowRight") {
                      activeGroupId = group.id;
                    }
                  }}
                >
                  {#if submenuSide === "left"}
                    <ChevronLeft class="size-4 shrink-0 opacity-60" />
                  {/if}
                  <span class="min-w-0 flex-1 truncate text-left">
                    {operationGroupName(group.id)}
                  </span>
                  {#if submenuSide !== "left"}
                    <ChevronRight class="size-4 shrink-0 opacity-60" />
                  {/if}
                </Button>
                {#if group.id === activeGroupId}
                  <div
                    class="absolute top-0 z-50 flex w-40 flex-col gap-1 rounded-md border bg-popover p-1 shadow-md {submenuPosition}"
                  >
                    {#each group.operations as operation (operation.type)}
                      <Button
                        variant="ghost"
                        size="sm"
                        class="w-full justify-start"
                        onclick={() => handleAdd(operation.type)}
                      >
                        {ruleTypeName(operation.type)}
                      </Button>
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        </PopoverContent>
      </PopoverRoot>
    </div>
  </div>
  <ScrollArea class="min-h-0 flex-1">
    <div class="flex flex-col gap-2 px-3 py-3">
      {#each rules as rule, index (rule.id)}
        <RuleCard
          {rule}
          {index}
          total={rules.length}
          validity={validity.find((item) => item.id === rule.id)}
          {onUpdate}
          {onRemove}
          {onMove}
        />
      {:else}
        <p class="py-6 text-center text-sm text-muted-foreground">{m.rename_empty_rules()}</p>
      {/each}
    </div>
  </ScrollArea>
  {#if showFooter}
    <div class="shrink-0 border-t p-3">
      {#if rules.length === 0}
        <div class="flex justify-center">
          <PopoverRoot bind:open={importOpen}>
            <PopoverTrigger>
              {#snippet child({ props })}
                <Button
                  {...props}
                  variant="outline"
                  size="sm"
                  class="w-full max-w-64"
                  role="combobox"
                  aria-expanded={importOpen}
                  aria-label={m.rename_import_favorite()}
                >
                  <Import />{m.rename_import_favorite()}
                </Button>
              {/snippet}
            </PopoverTrigger>
            <PopoverContent class="w-64 p-1" align="center">
              {#if favorites.length === 0}
                <p class="px-2 py-4 text-center text-sm text-muted-foreground">
                  {m.rename_import_empty()}
                </p>
              {:else}
                <div class="flex max-h-64 flex-col gap-1 overflow-y-auto" role="menu">
                  {#each favorites as favorite (favorite.name)}
                    <Button
                      variant="ghost"
                      size="sm"
                      class="w-full justify-between"
                      role="menuitem"
                      onclick={() => handleImport(favorite.name)}
                    >
                      <span class="min-w-0 flex-1 truncate text-left">{favorite.name}</span>
                      <span class="shrink-0 text-xs text-muted-foreground">
                        {favoriteCountText(favorite.ruleCount)}
                      </span>
                    </Button>
                  {/each}
                </div>
              {/if}
            </PopoverContent>
          </PopoverRoot>
        </div>
      {:else}
        <div class="flex gap-2">
          <Button variant="outline" size="sm" class="flex-1" onclick={handleClearAll}>
            <Eraser />{m.rename_clear_rules()}
          </Button>
          <Button variant="outline" size="sm" class="flex-1" onclick={() => onRequestSave?.()}>
            <Save />{m.rename_save_favorite()}
          </Button>
        </div>
      {/if}
    </div>
  {/if}
</div>
