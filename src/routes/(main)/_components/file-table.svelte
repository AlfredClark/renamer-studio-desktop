<script lang="ts">
  // 右栏：文件列表与新旧名对照预览，冲突行红色标记，移除经回调交由页面 state。
  // 列宽三态共享：表头与所有行共用同一模板字符串，分隔条仅表头可拖，行内放 8px 占位保对齐。
  import { ArrowDown, ArrowUp, ChevronsUpDown, TriangleAlert, X } from "@lucide/svelte";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import { m } from "#libs/i18n/paraglide/messages";
  import {
    DEFAULT_COLUMN_WIDTHS,
    MIN_COLUMN_PX,
    WIDTHS_STORAGE_KEY,
    adjustPair,
    parseStoredWidths,
    serializeWidths,
    templateFor,
    type ColumnKey,
    type ColumnWidths,
    type DividerId,
    type FileListSort,
    type SortKey,
  } from "#libs/rename/columns";
  import type { NameConflict, PreviewRow } from "#libs/rename/types";

  interface Props {
    rows: PreviewRow[];
    /** 是否显示路径列 */
    showPath: boolean;
    /** 文件标识到目录的映射 */
    dirs: Map<string, string>;
    /** 当前排序：空表示加入顺序 */
    sort?: FileListSort | null;
    /** 点击列头切换排序（无 → 升序 → 降序 → 无） */
    onSort?: (key: SortKey) => void;
    onRemove: (id: string) => void;
  }

  let { rows, showPath, dirs, sort = null, onSort, onRemove }: Props = $props();

  /** 分隔条两侧列 */
  const DIVIDER_PAIRS: Record<DividerId, readonly [ColumnKey, ColumnKey]> = {
    "name-path": ["name", "path"],
    "path-preview": ["path", "preview"],
    "name-preview": ["name", "preview"],
  };

  /** 列宽（百分比权重）：初始化读存量，坏值回落默认 */
  let widths = $state<ColumnWidths>(loadWidths());

  /** 拖拽中状态：仅事件流程使用，不参与渲染 */
  let drag: { divider: DividerId; startX: number; start: ColumnWidths } | null = null;

  /** 布局容器：拖拽时取宽度换算百分比 */
  let container: HTMLDivElement | undefined = $state();

  /** 当前模板：表头与每行共用 */
  const template = $derived(templateFor(widths, showPath));

  /** 读存量列宽 */
  function loadWidths(): ColumnWidths {
    try {
      return (
        parseStoredWidths(localStorage.getItem(WIDTHS_STORAGE_KEY)) ?? {
          ...DEFAULT_COLUMN_WIDTHS,
        }
      );
    } catch {
      return { ...DEFAULT_COLUMN_WIDTHS };
    }
  }

  /** 落盘列宽：存储不可用时保持内存态，不阻断交互 */
  function persist(): void {
    try {
      localStorage.setItem(WIDTHS_STORAGE_KEY, serializeWidths(widths));
    } catch {
      // 忽略存储失败
    }
  }

  /** 按差值调一对列宽 */
  function applyDelta(divider: DividerId, deltaPct: number, minPct: number): void {
    const [leftKey, rightKey] = DIVIDER_PAIRS[divider];
    const [left, right] = adjustPair(widths[leftKey], widths[rightKey], deltaPct, minPct);
    widths = { ...widths, [leftKey]: left, [rightKey]: right };
  }

  /** 分隔条按下：仅左键，捕获指针后移动即调宽 */
  function onDividerPointerDown(event: PointerEvent, divider: DividerId): void {
    if (event.button !== 0) {
      return;
    }
    (event.currentTarget as HTMLDivElement).setPointerCapture(event.pointerId);
    drag = { divider, startX: event.clientX, start: { ...widths } };
  }

  /** 分隔条移动：按容器宽度换算百分比，钳制最小列宽 */
  function onDividerPointerMove(event: PointerEvent): void {
    if (drag === null) {
      return;
    }
    const width = container?.clientWidth ?? 0;
    if (width <= 0) {
      return;
    }
    const [leftKey, rightKey] = DIVIDER_PAIRS[drag.divider];
    const deltaPct = ((event.clientX - drag.startX) / width) * 100;
    const minPct = (MIN_COLUMN_PX / width) * 100;
    const [left, right] = adjustPair(drag.start[leftKey], drag.start[rightKey], deltaPct, minPct);
    widths = { ...widths, [leftKey]: left, [rightKey]: right };
  }

  /** 分隔条松开：结算落盘 */
  function onDividerPointerUp(): void {
    if (drag === null) {
      return;
    }
    drag = null;
    persist();
  }

  /** 分隔条键盘：左右方向键步进 2 个百分点 */
  function onDividerKeyDown(event: KeyboardEvent, divider: DividerId): void {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") {
      return;
    }
    event.preventDefault();
    applyDelta(divider, event.key === "ArrowRight" ? 2 : -2, 5);
    persist();
  }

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

{#snippet sortIcon(key: SortKey)}
  {#if sort?.key === key}
    {#if sort.order === "asc"}
      <ArrowUp class="size-3.5 shrink-0" />
    {:else}
      <ArrowDown class="size-3.5 shrink-0" />
    {/if}
  {:else}
    <ChevronsUpDown class="size-3.5 shrink-0 opacity-60" />
  {/if}
{/snippet}

{#snippet divider(id: DividerId)}
  <div
    class="flex w-2 cursor-col-resize items-center justify-center self-stretch rounded outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
    role="slider"
    tabindex={0}
    aria-orientation="vertical"
    aria-label={m.rename_resize_column()}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(widths[DIVIDER_PAIRS[id][0]])}
    onpointerdown={(event) => onDividerPointerDown(event, id)}
    onpointermove={onDividerPointerMove}
    onpointerup={onDividerPointerUp}
    onpointercancel={onDividerPointerUp}
    onkeydown={(event) => onDividerKeyDown(event, id)}
  >
    <span class="h-4 w-px bg-border"></span>
  </div>
{/snippet}

<div class="flex min-h-0 flex-1 flex-col" bind:this={container}>
  <div
    class="grid shrink-0 items-center gap-2 border-b px-4 py-2 text-xs text-muted-foreground"
    style:grid-template-columns={template}
  >
    <button
      type="button"
      class="flex min-w-0 items-center gap-1 truncate text-left hover:text-foreground"
      onclick={() => onSort?.("name")}
      aria-label={m.rename_sort_by_name()}
      title={m.rename_sort_by_name()}
    >
      <span class="truncate">{m.rename_original_name()}</span>
      {@render sortIcon("name")}
    </button>
    {#if showPath}
      {@render divider("name-path")}
      <button
        type="button"
        class="flex min-w-0 items-center gap-1 truncate text-left hover:text-foreground"
        onclick={() => onSort?.("path")}
        aria-label={m.rename_sort_by_path()}
        title={m.rename_sort_by_path()}
      >
        <span class="truncate">{m.rename_path()}</span>
        {@render sortIcon("path")}
      </button>
      {@render divider("path-preview")}
    {:else}
      {@render divider("name-preview")}
    {/if}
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
            {const dir = $derived(dirs.get(row.id) ?? "")}
            <div
              class="grid items-center gap-2 rounded-lg px-2 py-1.5 hover:bg-muted {row.conflicts
                .length > 0
                ? 'bg-destructive/10'
                : ''}"
              style:grid-template-columns={template}
            >
              <span class="truncate text-sm tabular-nums" title={row.original}>{row.original}</span>
              {#if showPath}
                <span class="w-2"></span>
                <span class="truncate text-sm tabular-nums" title={dir}>{dir}</span>
                <span class="w-2"></span>
              {:else}
                <span class="w-2"></span>
              {/if}
              <div class="flex min-w-0 items-center gap-1">
                <span
                  class={[
                    "min-w-0 flex-1 truncate text-sm tabular-nums",
                    {
                      "text-destructive": row.conflicts.length > 0,
                      "text-muted-foreground":
                        row.conflicts.length === 0 && row.preview === row.original,
                    },
                  ]}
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
