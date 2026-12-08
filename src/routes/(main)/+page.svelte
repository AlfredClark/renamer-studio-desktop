<script lang="ts">
  // 首页工作台：左操作序列 + 右文件列表 + 实时预览；拖放加入文件，面板比例持久化。
  // 真写盘与文件对话框待后端阶段接入。
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import type { PaneGroupStorage } from "paneforge";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import {
    ResizableHandle,
    ResizablePane,
    ResizablePaneGroup,
  } from "#components/shadcn-svelte/resizable";
  import { reportCommandFailure } from "#libs/commands/cores";
  import { m } from "#libs/i18n/paraglide/messages";
  import { toast } from "#libs/utils/toast";
  import { pickFiles } from "#libs/rename/file-picker";
  import { previewNames, splitPath } from "#libs/rename/preview";
  import { createRule } from "#libs/rename/rules";
  import type { FileItem, RenameRule, RenameRuleType } from "#libs/rename/types";
  import FileTable from "./_components/file-table.svelte";
  import RuleSequence from "./_components/rule-sequence.svelte";
  import { SvelteSet } from "svelte/reactivity";

  /** 面板比例存 localStorage：键统一 app. 前缀 */
  const workbenchStorage: PaneGroupStorage = {
    getItem: (name) => localStorage.getItem(`app.${name}`),
    setItem: (name, value) => localStorage.setItem(`app.${name}`, value),
  };

  let files = $state<FileItem[]>([]);
  let rules = $state<RenameRule[]>([]);
  let isDragging = $state(false);

  const rows = $derived(previewNames(files, rules));
  const conflictCount = $derived(rows.filter((row) => row.conflicts.length > 0).length);
  const enabledRuleCount = $derived(rules.filter((rule) => rule.enabled).length);

  /** 拖放路径去重并入列表 */
  function addPaths(paths: string[]): void {
    const seen = new SvelteSet(files.map((file) => `${file.dir}/${file.name}`));
    for (const path of paths) {
      const { dir, name } = splitPath(path);
      const key = `${dir}/${name}`;
      if (name === "" || seen.has(key)) {
        continue;
      }
      seen.add(key);
      files.push({ id: crypto.randomUUID(), dir, name });
    }
  }

  /** 添加规则 */
  function addRule(type: RenameRuleType): void {
    rules.push(createRule(type, crypto.randomUUID()));
  }

  /** 更新整条规则 */
  function updateRule(next: RenameRule): void {
    rules = rules.map((rule) => (rule.id === next.id ? next : rule));
  }

  /** 删除规则 */
  function removeRule(id: string): void {
    rules = rules.filter((rule) => rule.id !== id);
  }

  /** 上下移动规则 */
  function moveRule(id: string, direction: -1 | 1): void {
    const index = rules.findIndex((rule) => rule.id === id);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= rules.length) {
      return;
    }
    const next = [...rules];
    [next[index], next[target]] = [next[target], next[index]];
    rules = next;
  }

  /** 选择文件：系统对话框多选，失败 toast 并上报 */
  async function selectFiles(): Promise<void> {
    try {
      addPaths(await pickFiles());
    } catch (error) {
      reportCommandFailure("[rename] 文件选择失败", error);
      toast.error(m.rename_pick_failed());
    }
  }

  /** 移除文件 */
  function removeFile(id: string): void {
    files = files.filter((file) => file.id !== id);
  }

  /** 清空文件 */
  function clearFiles(): void {
    files = [];
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        unlisten = await getCurrentWebview().onDragDropEvent((event) => {
          if (event.payload.type === "drop") {
            isDragging = false;
            addPaths(event.payload.paths);
          } else if (event.payload.type === "leave") {
            isDragging = false;
          } else {
            isDragging = true;
          }
        });
      } catch {
        // 浏览器预览无 Tauri 运行时，拖放不可用，其余功能不受影响
      }
    })();
    return () => {
      unlisten?.();
    };
  });
</script>

<div class="flex h-full min-h-0 w-full">
  <ResizablePaneGroup
    direction="horizontal"
    autoSaveId="workbench-split"
    storage={workbenchStorage}
  >
    <ResizablePane defaultSize={30} minSize={20} maxSize={40} order={1}>
      <div class="h-full min-h-0 border-r">
        <RuleSequence
          {rules}
          onAdd={addRule}
          onUpdate={updateRule}
          onRemove={removeRule}
          onMove={moveRule}
        />
      </div>
    </ResizablePane>
    <ResizableHandle withHandle />
    <ResizablePane order={2}>
      <div class="flex h-full min-h-0 flex-col">
        <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
          <h2 class="flex items-center gap-2 text-sm font-medium">
            {m.rename_file_list()}
            <Badge variant="secondary">{files.length}</Badge>
          </h2>
          <div class="flex shrink-0 items-center gap-2">
            <Button variant="outline" size="sm" onclick={selectFiles}>
              {m.rename_select_files()}
            </Button>
            <Button variant="outline" size="sm" disabled={files.length === 0} onclick={clearFiles}>
              {m.rename_clear_list()}
            </Button>
          </div>
        </div>
        <FileTable {rows} onRemove={removeFile} />
        <div class="shrink-0 border-t px-4 py-1.5 text-xs text-muted-foreground">
          <span>
            {m.rename_status_summary({
              files: files.length,
              rules: enabledRuleCount,
              conflicts: conflictCount,
            })}
          </span>
        </div>
      </div>
    </ResizablePane>
  </ResizablePaneGroup>
  {#if isDragging}
    <div
      class="pointer-events-none absolute inset-0 z-10 flex items-center justify-center border-2 border-dashed border-primary bg-background/80"
    >
      <p class="text-sm font-medium">{m.rename_drop_hint()}</p>
    </div>
  {/if}
</div>
