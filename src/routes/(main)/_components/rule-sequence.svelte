<script lang="ts">
  // 左栏：标题 + 添加操作分组下拉 + 规则序列（滚动），增删排序经回调交由页面 state。
  // 下拉用受控 Popover（同字体选择器），保证 jsdom 可测与开关可预期；无默认展开，
  // 悬停或激活（点击 / 回车 / 右方向键）分组后在右侧浮出二级菜单。
  // 注意：打开时的自动聚焦不展开（此前 onfocus 展开会被自动聚焦误触发，表现为默认展开）。
  import { ChevronRight, Plus } from "@lucide/svelte";
  import { Button } from "#components/shadcn-svelte/button";
  import {
    Content as PopoverContent,
    Root as PopoverRoot,
    Trigger as PopoverTrigger,
  } from "#components/shadcn-svelte/popover";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import { m } from "#libs/i18n/paraglide/messages";
  import { OPERATION_GROUPS, type OperationGroup } from "#libs/rename/operations";
  import type { RenameRule, RenameRuleType, RuleValidity } from "#libs/rename/types";
  import RuleCard from "./rule-card.svelte";
  import { operationGroupName, ruleTypeName } from "./rule-names";

  interface Props {
    rules: RenameRule[];
    /** 后端给出的逐规则可用性 */
    validity: RuleValidity[];
    onAdd: (type: RenameRuleType) => void;
    onUpdate: (rule: RenameRule) => void;
    onRemove: (id: string) => void;
    onMove: (id: string, direction: -1 | 1) => void;
  }

  let { rules, validity, onAdd, onUpdate, onRemove, onMove }: Props = $props();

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
</script>

<div class="flex h-full min-h-0 flex-col">
  <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
    <h2 class="text-sm font-medium">{m.rename_rule_sequence()}</h2>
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
                <span class="min-w-0 flex-1 truncate text-left">
                  {operationGroupName(group.id)}
                </span>
                <ChevronRight class="size-4 shrink-0 opacity-60" />
              </Button>
              {#if group.id === activeGroupId}
                <div
                  class="absolute top-0 left-full z-50 ml-2 flex w-40 flex-col gap-1 rounded-md border bg-popover p-1 shadow-md"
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
</div>
