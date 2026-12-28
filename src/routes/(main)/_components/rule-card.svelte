<script lang="ts">
  // 单条规则卡片：序号徽标 + 类型名 + 启用开关 + 排序 / 删除，参数表单下沉子组件。
  import { ArrowDown, ArrowUp, Trash2 } from "@lucide/svelte";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import { Switch } from "#components/shadcn-svelte/switch";
  import { m } from "#libs/i18n/paraglide/messages";
  import type { RenameRule, RuleValidity } from "#libs/rename/types";
  import RuleFields from "./rule-fields.svelte";
  import { ruleTypeName } from "./rule-names";

  interface Props {
    rule: RenameRule;
    index: number;
    total: number;
    /** 后端给出的可用性；缺失时表单不报不可用 */
    validity: RuleValidity | undefined;
    onUpdate: (rule: RenameRule) => void;
    onRemove: (id: string) => void;
    onMove: (id: string, direction: -1 | 1) => void;
  }

  let { rule, index, total, validity, onUpdate, onRemove, onMove }: Props = $props();
</script>

<div class="shrink-0 rounded-xl border bg-card p-3">
  <div class="flex items-center gap-2">
    <Badge variant="secondary">{index + 1}</Badge>
    <span class="min-w-0 flex-1 truncate text-sm font-medium">{ruleTypeName(rule.type)}</span>
    <Switch
      checked={rule.enabled}
      onCheckedChange={(enabled) => onUpdate({ ...rule, enabled })}
      aria-label={m.rename_enable_rule()}
    />
    <Button
      variant="ghost"
      size="icon-sm"
      disabled={index === 0}
      onclick={() => onMove(rule.id, -1)}
      aria-label={m.rename_move_up()}
    >
      <ArrowUp />
    </Button>
    <Button
      variant="ghost"
      size="icon-sm"
      disabled={index === total - 1}
      onclick={() => onMove(rule.id, 1)}
      aria-label={m.rename_move_down()}
    >
      <ArrowDown />
    </Button>
    <Button
      variant="ghost"
      size="icon-sm"
      onclick={() => onRemove(rule.id)}
      aria-label={m.rename_remove()}
    >
      <Trash2 />
    </Button>
  </div>
  <div class={["mt-2", { "opacity-50": !rule.enabled }]}>
    <RuleFields {rule} {validity} {onUpdate} />
  </div>
</div>
