<script lang="ts">
  // 左栏：标题 + 添加操作下拉 + 规则序列（滚动），增删排序经回调交由页面 state。
  // 下拉用受控 Popover（同字体选择器），保证 jsdom 可测与开关可预期。
  import { Plus } from "@lucide/svelte";
  import { Button } from "#components/shadcn-svelte/button";
  import {
    Content as PopoverContent,
    Root as PopoverRoot,
    Trigger as PopoverTrigger,
  } from "#components/shadcn-svelte/popover";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import { m } from "#libs/i18n/paraglide/messages";
  import type { RenameRule, RenameRuleType } from "#libs/rename/types";
  import RuleCard from "./rule-card.svelte";
  import { ruleTypeName } from "./rule-names";

  interface Props {
    rules: RenameRule[];
    onAdd: (type: RenameRuleType) => void;
    onUpdate: (rule: RenameRule) => void;
    onRemove: (id: string) => void;
    onMove: (id: string, direction: -1 | 1) => void;
  }

  let { rules, onAdd, onUpdate, onRemove, onMove }: Props = $props();

  const ruleTypes: RenameRuleType[] = ["replace", "case", "serial", "affix"];

  /** 添加下拉开关：受控，选中后关闭 */
  let addOpen = $state(false);

  function handleAdd(type: RenameRuleType): void {
    onAdd(type);
    addOpen = false;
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
        <div class="flex flex-col gap-1">
          {#each ruleTypes as type (type)}
            <Button
              variant="ghost"
              size="sm"
              class="w-full justify-start"
              onclick={() => handleAdd(type)}
            >
              {ruleTypeName(type)}
            </Button>
          {/each}
        </div>
      </PopoverContent>
    </PopoverRoot>
  </div>
  <ScrollArea class="min-h-0 flex-1">
    <div class="flex flex-col gap-2 px-3 py-3">
      {#each rules as rule, index (rule.id)}
        <RuleCard {rule} {index} total={rules.length} {onUpdate} {onRemove} {onMove} />
      {:else}
        <p class="py-6 text-center text-sm text-muted-foreground">{m.rename_empty_rules()}</p>
      {/each}
    </div>
  </ScrollArea>
</div>
