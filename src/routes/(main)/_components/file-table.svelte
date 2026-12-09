<script lang="ts">
  // 右栏：文件列表与新旧名对照预览，冲突行红色标记，移除经回调交由页面 state。
  import { ArrowRight, TriangleAlert, X } from "@lucide/svelte";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import { m } from "#libs/i18n/paraglide/messages";
  import type { NameConflict, PreviewRow } from "#libs/rename/types";

  interface Props {
    rows: PreviewRow[];
    onRemove: (id: string) => void;
  }

  let { rows, onRemove }: Props = $props();

  /** 冲突标记展示名 */
  function conflictName(conflict: NameConflict): string {
    switch (conflict) {
      case "duplicate":
        return m.rename_conflict_duplicate();
      case "empty":
        return m.rename_conflict_empty();
      case "illegal-chars":
        return m.rename_conflict_illegal();
      case "case-only":
        return m.rename_conflict_case();
    }
  }
</script>

<div class="flex min-h-0 flex-1 flex-col">
  <div
    class="grid shrink-0 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)_auto] items-center gap-2 border-b px-4 py-2 text-xs text-muted-foreground"
  >
    <span class="truncate">{m.rename_original_name()}</span>
    <span class="w-4"></span>
    <span class="truncate">{m.rename_preview_name()}</span>
    <span class="w-7"></span>
  </div>
  {#if rows.length === 0}
    <p
      class="flex flex-1 items-center justify-center p-6 text-center text-sm text-muted-foreground"
    >
      {m.rename_empty_files()}
    </p>
  {:else}
    <ScrollArea class="min-h-0 flex-1">
      <div class="px-4 py-2">
        <div class="flex flex-col gap-1">
          {#each rows as row (row.id)}
            <div
              class="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)_auto] items-center gap-2 rounded-lg px-2 py-1.5 hover:bg-muted {row
                .conflicts.length > 0
                ? 'bg-destructive/10'
                : ''}"
            >
              <span class="truncate text-sm tabular-nums" title={row.original}>{row.original}</span>
              <ArrowRight class="size-4 shrink-0 text-muted-foreground" />
              <div class="flex min-w-0 items-center gap-1">
                <span
                  class="min-w-0 flex-1 truncate text-sm tabular-nums"
                  class:text-destructive={row.conflicts.length > 0}
                  class:text-muted-foreground={row.conflicts.length === 0 &&
                    row.preview === row.original}
                  title={row.preview}
                >
                  {row.preview}
                </span>
                {#if row.conflicts.length > 0}
                  <TriangleAlert class="size-4 shrink-0 text-destructive" />
                  {#each row.conflicts as conflict (conflict)}
                    <Badge variant="destructive" class="shrink-0">{conflictName(conflict)}</Badge>
                  {/each}
                {/if}
              </div>
              <span class="flex items-center gap-1">
                <Button
                  variant="ghost"
                  size="icon-sm"
                  class="hover:bg-destructive/10 hover:text-destructive dark:hover:bg-destructive/20"
                  onclick={() => onRemove(row.id)}
                  aria-label={m.rename_remove()}
                >
                  <X />
                </Button>
              </span>
            </div>
          {/each}
        </div>
      </div>
    </ScrollArea>
  {/if}
</div>
