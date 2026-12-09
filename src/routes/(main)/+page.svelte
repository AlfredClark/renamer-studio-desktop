<script lang="ts">
  // 首页工作台：左操作序列 + 右文件列表 + 后端权威预览；拖放加入文件，面板比例持久化。
  // 预览语义唯一真源是后端引擎：输入经防抖下发，过期响应丢弃，失败保旧行；
  // 首次成功前失败静默（多为浏览器无运行时），之后失败才提示。
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { X } from "@lucide/svelte";
  import type { PaneGroupStorage } from "paneforge";
  import { Badge } from "#components/shadcn-svelte/badge";
  import { Button } from "#components/shadcn-svelte/button";
  import {
    ResizableHandle,
    ResizablePane,
    ResizablePaneGroup,
  } from "#components/shadcn-svelte/resizable";
  import { Switch } from "#components/shadcn-svelte/switch";
  import ConfirmDialog from "#components/common/confirm-dialog.svelte";
  import commands from "#libs/commands";
  import { reportCommandFailure } from "#libs/commands/cores";
  import { favoriteState, findFavorite, loadFavorites } from "#libs/hooks/favorites.svelte";
  import { m } from "#libs/i18n/paraglide/messages";
  import { toast } from "#libs/utils/toast";
  import { pickFiles } from "#libs/rename/file-picker";
  import { SHOW_PATH_STORAGE_KEY, type FileListSort, type SortKey } from "#libs/rename/columns";
  import { splitPath } from "#libs/rename/preview";
  import { createPreviewClient } from "#libs/rename/preview-client";
  import { createRule } from "#libs/rename/rules";
  import type {
    AbortReason,
    ApplyReport,
    ExpectedName,
    FileItem,
    PreviewReport,
    PreviewRow,
    RenameRule,
    RenameRuleType,
  } from "#libs/rename/types";
  import FileTable from "./_components/file-table.svelte";
  import RuleSequence from "./_components/rule-sequence.svelte";
  import SaveFavoriteDialog from "./_components/save-favorite-dialog.svelte";
  import { SvelteSet } from "svelte/reactivity";

  /** 面板比例存 localStorage：键统一 app. 前缀 */
  const workbenchStorage: PaneGroupStorage = {
    getItem: (name) => localStorage.getItem(`app.${name}`),
    setItem: (name, value) => localStorage.setItem(`app.${name}`, value),
  };

  /** 读路径列显隐偏好 */
  function loadShowPath(): boolean {
    try {
      return localStorage.getItem(SHOW_PATH_STORAGE_KEY) === "true";
    } catch {
      return false;
    }
  }

  let files = $state<FileItem[]>([]);
  let rules = $state<RenameRule[]>([]);
  let isDragging = $state(false);

  /** 是否显示路径列：存量偏好，坏值回落隐藏 */
  let showPath = $state(loadShowPath());

  /** 文件列表排序：空表示加入顺序 */
  let sort = $state<FileListSort | null>(null);

  /** 点击列头循环切换：无 → 升序 → 降序 → 无（恢复加入顺序） */
  function cycleSort(key: SortKey): void {
    if (sort?.key !== key) {
      sort = { key, order: "asc" };
    } else if (sort.order === "asc") {
      sort = { key, order: "desc" };
    } else {
      sort = null;
    }
    applySort();
  }

  /** 按当前排序重排列表；序号恒按重排后的位置取值 */
  function applySort(): void {
    const current = sort;
    if (current === null) {
      files = [...files].sort((a, b) => (a.addedIndex ?? 0) - (b.addedIndex ?? 0));
      return;
    }
    const collator = new Intl.Collator(undefined, { numeric: true });
    const direction = current.order === "asc" ? 1 : -1;
    files = [...files].sort((a, b) => {
      const left = current.key === "name" ? a.name : a.dir;
      const right = current.key === "name" ? b.name : b.dir;
      return collator.compare(left, right) * direction;
    });
  }

  /** 后端权威预览报告；空时回落原名展示 */
  let report = $state<PreviewReport | null>(null);
  /** 预览请求在途 */
  let previewPending = $state(false);
  /** 是否拿到过一次成功预览（浏览器降级判断） */
  let previewSeen = $state(false);
  /** 应用结果提示条：中止或部分失败时展示，成功后由新预览清空 */
  let applyNotice = $state<{ title: string; detail: string | null } | null>(null);
  /** 应用确认弹窗 */
  let confirmOpen = $state(false);
  /** 应用执行中 */
  let applying = $state(false);
  /** 保存为常用弹窗 */
  let saveOpen = $state(false);

  /** 常用元数据：导入下拉用 */
  const favoriteMetas = $derived(favoriteState.metas ?? []);

  const rows: PreviewRow[] = $derived(
    report?.rows ??
      files.map((file) => ({
        id: file.id,
        original: file.name,
        preview: file.name,
        conflicts: [],
      })),
  );
  const conflictCount = $derived(rows.filter((row) => row.conflicts.length > 0).length);
  const enabledRuleCount = $derived(rules.filter((rule) => rule.enabled).length);

  /** 有启用的规则不可用（非法正则 / 不支持的替换符）时禁止应用 */
  const invalidActive = $derived(
    (report?.ruleValidity ?? []).some(
      (item) =>
        (!item.valid || item.unsupportedReplacement) &&
        rules.some((rule) => rule.id === item.id && rule.enabled),
    ),
  );
  const canApply = $derived(
    files.length > 0 &&
      enabledRuleCount > 0 &&
      report !== null &&
      !previewPending &&
      !invalidActive &&
      !applying,
  );

  /** 预览客户端：成功落报告并清提示条，失败保旧行 */
  const previewClient = createPreviewClient({
    onReport: (next) => {
      report = next;
      previewPending = false;
      previewSeen = true;
      applyNotice = null;
    },
    onError: (error) => {
      previewPending = false;
      if (previewSeen) {
        reportCommandFailure("[rename] 预览更新失败", error);
        toast.error(m.rename_preview_failed());
      }
    },
  });

  /** 文件标识到目录的映射：路径列展示用 */
  const dirs = $derived(new Map(files.map((file) => [file.id, file.dir] as const)));

  /** 文件或规则变化即刷新预览；空列表直接清空 */
  $effect(() => {
    if (files.length === 0) {
      report = null;
      previewPending = false;
      return;
    }
    previewPending = true;
    previewClient.request(files, rules);
  });

  /** 路径列显隐落盘 */
  $effect(() => {
    try {
      localStorage.setItem(SHOW_PATH_STORAGE_KEY, String(showPath));
    } catch {
      // 存储不可用时保持内存态，不阻断交互
    }
  });

  /** 加入顺序号：恢复原序用，单调递增 */
  let nextAddedIndex = 0;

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
      files.push({ id: crypto.randomUUID(), dir, name, addedIndex: nextAddedIndex++ });
    }
  }

  /** 已有常用名：保存弹窗的重名判断用 */
  const existingFavoriteNames = $derived(favoriteMetas.map((item) => item.name));

  /** 导入指定常用：重新生成规则标识后整组放入（仅空列表时可触发） */
  function importFavorite(name: string): void {
    const favorite = findFavorite(name);
    if (favorite === undefined) {
      toast.error(m.rename_import_missing());
      return;
    }
    rules = favorite.rules.map((rule) => ({ ...rule, id: crypto.randomUUID() }));
    toast.success(m.rename_import_success({ name }));
  }

  /** 保存为常用：写盘成功后关弹窗并刷新列表，失败保持弹窗可重试 */
  async function saveFavorite(name: string, overwrite: boolean): Promise<void> {
    if (rules.length === 0) {
      return;
    }
    const result = await commands.saveFavorite(name, rules, overwrite).result();
    if (result.status === "error") {
      reportCommandFailure("[favorites] 保存常用失败", result.error);
      toast.error(m.rename_save_failed());
      return;
    }
    toast.success(m.rename_save_success());
    saveOpen = false;
    await loadFavorites();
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

  /** 中止原因文案 */
  function abortMessage(abort: AbortReason | null | undefined): string {
    switch (abort?.reason) {
      case "preview-mismatch":
        return m.rename_abort_preview_mismatch();
      case "invalid-rule":
        return m.rename_abort_invalid_rule();
      case "unsupported-replacement":
        return m.rename_abort_unsupported_replacement();
      case "empty-name":
        return m.rename_abort_empty_name();
      case "illegal-chars":
        return m.rename_abort_illegal_chars();
      case "duplicate":
        return m.rename_abort_duplicate();
      case "cross-collision":
        return m.rename_abort_cross_collision();
      case "target-exists":
        return m.rename_abort_target_exists();
      default:
        return m.rename_apply_failed();
    }
  }

  /** 应用总结文案 */
  function summaryMessage(data: ApplyReport): string {
    const renamed = data.results.filter((item) => item.outcome.outcome === "renamed").length;
    const unchanged = data.results.filter(
      (item) => item.outcome.outcome === "unchanged-identical",
    ).length;
    const failed = data.results.filter((item) => item.outcome.outcome === "failed").length;
    return m.rename_apply_summary({ renamed, unchanged, failed });
  }

  /** 执行应用：期望即当前展示行，后端复算比对，成功后按行更新文件名 */
  async function applyRename(): Promise<void> {
    const snapshot = rows;
    const expected: ExpectedName[] = snapshot.map((row) => ({
      id: row.id,
      preview: row.preview,
    }));
    applying = true;
    const result = await commands.applyRename(files, rules, expected).result();
    applying = false;
    if (result.status === "error") {
      reportCommandFailure("[rename] 应用失败", result.error);
      applyNotice = { title: m.rename_apply_failed(), detail: null };
      toast.error(m.rename_apply_failed());
      return;
    }
    const data = result.data;
    if (!data.executed) {
      const title = abortMessage(data.abort);
      applyNotice = { title, detail: null };
      toast.error(title);
      return;
    }
    const previewById = new Map(expected.map((item) => [item.id, item.preview] as const));
    files = files.map((file) => {
      const outcome = data.results.find((item) => item.id === file.id)?.outcome.outcome;
      if (outcome !== "renamed") {
        return file;
      }
      const next = previewById.get(file.id);
      return next === undefined ? file : { ...file, name: next };
    });
    const failedNames = data.results
      .filter((item) => item.outcome.outcome === "failed")
      .map((item) => snapshot.find((row) => row.id === item.id)?.original ?? item.id);
    const summary = summaryMessage(data);
    if (failedNames.length > 0) {
      applyNotice = { title: summary, detail: failedNames.join("、") };
      toast.warning(summary);
    } else {
      toast.success(summary);
    }
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;
    void loadFavorites();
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

  onDestroy(() => previewClient.dispose());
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
          validity={report?.ruleValidity ?? []}
          favorites={favoriteMetas}
          onAdd={addRule}
          onUpdate={updateRule}
          onRemove={removeRule}
          onMove={moveRule}
          onImportFavorite={importFavorite}
          onRequestSave={() => (saveOpen = true)}
          onClearAll={() => {
            rules = [];
          }}
        />
      </div>
    </ResizablePane>
    <ResizableHandle withHandle />
    <ResizablePane order={2}>
      <div class="flex h-full min-h-0 flex-col">
        <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
          <h2 class="flex min-w-0 items-center gap-2 text-sm font-medium">
            <span class="truncate">{m.rename_file_list()}</span>
            <Badge variant="secondary">{files.length}</Badge>
            <Switch
              checked={showPath}
              onCheckedChange={(value) => (showPath = value)}
              aria-label={m.rename_show_path()}
              title={m.rename_show_path()}
            />
            <button
              type="button"
              class="cursor-pointer text-xs font-normal text-muted-foreground outline-none hover:text-foreground focus-visible:underline"
              onclick={() => (showPath = !showPath)}
            >
              {m.rename_show_path()}
            </button>
          </h2>
          <div class="flex shrink-0 items-center gap-2">
            <Button variant="outline" size="sm" onclick={selectFiles}>
              {m.rename_select_files()}
            </Button>
            <Button variant="outline" size="sm" disabled={files.length === 0} onclick={clearFiles}>
              {m.rename_clear_list()}
            </Button>
            <Button
              variant="default"
              size="sm"
              disabled={!canApply}
              onclick={() => (confirmOpen = true)}
            >
              {m.rename_apply()}
            </Button>
          </div>
        </div>
        <FileTable {rows} {showPath} {dirs} {sort} onSort={cycleSort} onRemove={removeFile} />
        {#if applyNotice !== null}
          <div
            class="flex shrink-0 items-start justify-between gap-2 border-t border-destructive/30 bg-destructive/10 px-4 py-1.5 text-xs"
          >
            <div class="min-w-0">
              <p class="font-medium text-destructive">{applyNotice.title}</p>
              {#if applyNotice.detail !== null}
                <p class="truncate text-muted-foreground" title={applyNotice.detail}>
                  {applyNotice.detail}
                </p>
              {/if}
            </div>
            <Button
              variant="ghost"
              size="icon-sm"
              onclick={() => (applyNotice = null)}
              aria-label={m.rename_dismiss()}
            >
              <X />
            </Button>
          </div>
        {/if}
        <div class="flex shrink-0 justify-end border-t px-4 py-1.5 text-xs text-muted-foreground">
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
<ConfirmDialog
  bind:open={confirmOpen}
  title={m.rename_apply_confirm_title()}
  description={m.rename_apply_confirm_description({ files: files.length })}
  cancelLabel={m.rename_apply_confirm_cancel()}
  confirmLabel={m.rename_apply_confirm_ok()}
  onConfirm={applyRename}
/>
<SaveFavoriteDialog
  bind:open={saveOpen}
  existingNames={existingFavoriteNames}
  onSave={saveFavorite}
/>
