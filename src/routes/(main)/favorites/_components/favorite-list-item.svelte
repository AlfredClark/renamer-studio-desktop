<script lang="ts">
  // 常用列表项：名称 + 条数徽标 + 删除按钮；选中高亮，点击名称选中，点击删除请求确认。
  import { Trash2 } from "@lucide/svelte";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import { m } from "#libs/i18n/paraglide/messages";

  interface Props {
    name: string;
    ruleCount: number;
    selected: boolean;
    onSelect: (name: string) => void;
    onDelete: (name: string) => void;
  }

  let { name, ruleCount, selected, onSelect, onDelete }: Props = $props();
</script>

<div class="flex items-center gap-1">
  <Button
    variant={selected ? "secondary" : "ghost"}
    size="sm"
    class="min-w-0 flex-1 justify-between"
    aria-current={selected ? "page" : undefined}
    onclick={() => onSelect(name)}
  >
    <span class="min-w-0 flex-1 truncate text-left">{name}</span>
    <Badge variant="secondary" class="shrink-0">
      {m.favorites_rule_count({ count: ruleCount })}
    </Badge>
  </Button>
  <Button
    variant="ghost"
    size="icon-sm"
    class="shrink-0 hover:bg-destructive/10 hover:text-destructive dark:hover:bg-destructive/20"
    aria-label={m.favorites_delete({ name })}
    title={m.favorites_delete({ name })}
    onclick={() => onDelete(name)}
  >
    <Trash2 />
  </Button>
</div>
