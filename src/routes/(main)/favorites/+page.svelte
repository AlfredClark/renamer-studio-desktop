<script lang="ts">
  // 常用页：左栏常用列表 + 右栏规则编辑器（复用首页操作序列），脏时保存按钮可用。
  // 切换选中且有未保存修改时确认框拦截；规则可用性经后端 validate_rules 实时校验。
  import { onMount } from "svelte";
  import { RefreshCw } from "@lucide/svelte";
  import type { PaneGroupStorage } from "paneforge";
  import { Button } from "#components/shadcn-svelte/button";
  import { ScrollArea } from "#components/shadcn-svelte/scroll-area";
  import ConfirmDialog from "#components/common/confirm-dialog.svelte";
  import {
    ResizableHandle,
    ResizablePane,
    ResizablePaneGroup,
  } from "#components/shadcn-svelte/resizable";
  import commands from "#libs/commands";
  import { reportCommandFailure } from "#libs/commands/cores";
  import {
    deleteFavorite,
    favoriteState,
    findFavorite,
    loadFavorites,
    refreshFavorites,
  } from "#libs/hooks/favorites.svelte";
  import { m } from "#libs/i18n/paraglide/messages";
  import { toast } from "#libs/utils/toast";
  import { createRule } from "#libs/rename/rules";
  import type { RenameRule, RenameRuleType, RuleValidity } from "#libs/rename/types";
  import RuleSequence from "../_components/rule-sequence.svelte";
  import FavoriteListItem from "./_components/favorite-list-item.svelte";

  /** 面板比例存 localStorage：键统一 app. 前缀，与首页互不干扰 */
  const favoritesStorage: PaneGroupStorage = {
    getItem: (name) => localStorage.getItem(`app.${name}`),
    setItem: (name, value) => localStorage.setItem(`app.${name}`, value),
  };

  /** 选中常用名：空表示未选中 */
  let selectedName = $state<string | null>(null);

  /** 右栏编辑中的规则：选中时深拷贝一份，与共享态隔离 */
  let editing = $state<RenameRule[]>([]);

  /** 脏判断基线：选中/保存成功时快照；初始与空编辑一致 */
  let baseline = $state("[]");

  /** 编辑中规则的可用性：经后端 validate_rules 实时校验 */
  let validity = $state<RuleValidity[]>([]);

  /** 校验序号：丢弃过期响应 */
  let validateSeq = 0;

  /** 切换确认弹窗 */
  let confirmOpen = $state(false);
  /** 待切换的目标 */
  let pendingName: string | null = null;

  /** 保存执行中 */
  let saving = $state(false);

  /** 刷新执行中 */
  let refreshing = $state(false);

  /** 待删除的常用名 */
  let deleteTarget = $state<string | null>(null);

  /** 删除确认弹窗 */
  let deleteOpen = $state(false);

  /** 脏标记：编辑内容与基线不一致 */
  const dirty = $derived(JSON.stringify(editing) !== baseline);

  /** 有启用的规则不可用时禁止保存（与首页应用门禁同口径） */
  const invalidActive = $derived(
    validity.some(
      (item) =>
        (!item.valid || item.unsupportedReplacement) &&
        editing.some((rule) => rule.id === item.id && rule.enabled),
    ),
  );

  /** 保存按钮可用：有选中、脏、无不可用规则、非执行中 */
  const canSave = $derived(selectedName !== null && dirty && !invalidActive && !saving);

  onMount(() => {
    void (async () => {
      await loadFavorites();
      autoSelectFirst();
    })();
  });

  /** 无选中时自动选中第一个 */
  function autoSelectFirst(): void {
    if (selectedName !== null) {
      return;
    }
    const first = favoriteState.details?.[0]?.name;
    if (first !== undefined) {
      selectFavorite(first);
    }
  }

  /** 选中常用：拷贝规则并重建基线，请求校验 */
  function selectFavorite(name: string): void {
    const favorite = findFavorite(name);
    if (favorite === undefined) {
      return;
    }
    selectedName = name;
    editing = favorite.rules.map((rule) => ({ ...rule }));
    baseline = JSON.stringify(editing);
    void requestValidation();
  }

  /** 请求校验：序号守卫丢弃过期响应 */
  async function requestValidation(): Promise<void> {
    validateSeq += 1;
    const snapshot = validateSeq;
    const result = await commands.validateRules(editing).result();
    if (snapshot !== validateSeq) {
      return;
    }
    if (result.status === "error") {
      reportCommandFailure("[favorites] 校验规则失败", result.error);
      return;
    }
    validity = result.data;
  }

  /** 点击左侧项：脏时确认框拦截，否则直接切换 */
  function handleSelect(name: string): void {
    if (name === selectedName) {
      return;
    }
    if (!dirty) {
      selectFavorite(name);
      return;
    }
    pendingName = name;
    confirmOpen = true;
  }

  /** 确认切换：丢弃未保存修改 */
  function confirmSwitch(): void {
    if (pendingName !== null) {
      selectFavorite(pendingName);
    }
    pendingName = null;
  }

  /** 添加规则 */
  function addRule(type: RenameRuleType): void {
    editing.push(createRule(type, crypto.randomUUID()));
    void requestValidation();
  }

  /** 更新整条规则 */
  function updateRule(next: RenameRule): void {
    editing = editing.map((rule) => (rule.id === next.id ? next : rule));
    void requestValidation();
  }

  /** 删除规则 */
  function removeRule(id: string): void {
    editing = editing.filter((rule) => rule.id !== id);
    void requestValidation();
  }

  /** 上下移动规则 */
  function moveRule(id: string, direction: -1 | 1): void {
    const index = editing.findIndex((rule) => rule.id === id);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= editing.length) {
      return;
    }
    const next = [...editing];
    [next[index], next[target]] = [next[target], next[index]];
    editing = next;
  }

  /** 保存当前编辑（覆盖同名常用），成功后刷新基线与列表 */
  async function saveFavorite(): Promise<void> {
    if (selectedName === null || !dirty) {
      return;
    }
    saving = true;
    const result = await commands.saveFavorite(selectedName, editing, true).result();
    saving = false;
    if (result.status === "error") {
      reportCommandFailure("[favorites] 保存常用失败", result.error);
      toast.error(m.rename_save_failed());
      return;
    }
    toast.success(m.rename_save_success());
    baseline = JSON.stringify(editing);
    await loadFavorites();
  }

  /** 请求删除常用：打开确认弹窗 */
  function requestDelete(name: string): void {
    deleteTarget = name;
    deleteOpen = true;
  }

  /** 确认删除：删文件与记录，被删的是当前选中则清空编辑器 */
  async function confirmDelete(): Promise<void> {
    const name = deleteTarget;
    deleteTarget = null;
    if (name === null) {
      return;
    }
    const ok = await deleteFavorite(name);
    if (!ok) {
      toast.error(m.favorites_delete_failed());
      return;
    }
    toast.success(m.favorites_delete_success({ name }));
    if (selectedName === name) {
      selectedName = null;
      editing = [];
      baseline = JSON.stringify(editing);
      validity = [];
    }
    await loadFavorites();
  }

  /** 手动刷新：失败 toast 提示 */
  async function handleRefresh(): Promise<void> {
    refreshing = true;
    const ok = await refreshFavorites();
    refreshing = false;
    if (ok) {
      autoSelectFirst();
    } else {
      toast.error(m.favorites_load_failed());
    }
  }
</script>

<div class="flex h-full min-h-0 w-full">
  <ResizablePaneGroup
    direction="horizontal"
    autoSaveId="favorites-split"
    storage={favoritesStorage}
  >
    <ResizablePane defaultSize={30} minSize={20} maxSize={40} order={1}>
      <div class="flex h-full min-h-0 flex-col">
        <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
          <h2 class="text-sm font-medium">{m.page_favorites_title()}</h2>
          <Button variant="outline" size="sm" disabled={refreshing} onclick={handleRefresh}>
            <RefreshCw />{m.favorites_refresh()}
          </Button>
        </div>
        <ScrollArea class="min-h-0 flex-1">
          <div class="flex flex-col gap-1 px-3 py-3">
            {#if favoriteState.details === null && !favoriteState.failed}
              <p class="py-6 text-center text-sm text-muted-foreground">{m.favorites_loading()}</p>
            {:else if favoriteState.failed || favoriteState.details === null}
              <div class="flex flex-col items-center gap-3 py-6">
                <p class="text-center text-sm text-destructive">{m.favorites_load_failed()}</p>
                <Button variant="outline" size="sm" disabled={refreshing} onclick={handleRefresh}>
                  <RefreshCw />{m.favorites_refresh()}
                </Button>
              </div>
            {:else if favoriteState.details.length === 0}
              <p class="py-6 text-center text-sm text-muted-foreground">{m.favorites_empty()}</p>
            {:else}
              {#each favoriteState.details as favorite (favorite.name)}
                <FavoriteListItem
                  name={favorite.name}
                  ruleCount={favorite.rules.length}
                  selected={favorite.name === selectedName}
                  onSelect={handleSelect}
                  onDelete={requestDelete}
                />
              {/each}
            {/if}
          </div>
        </ScrollArea>
      </div>
    </ResizablePane>
    <ResizableHandle withHandle />
    <ResizablePane order={2}>
      <div class="h-full min-h-0">
        {#if selectedName === null}
          <p
            class="flex h-full items-center justify-center p-6 text-center text-sm text-muted-foreground"
          >
            {m.favorites_select_hint()}
          </p>
        {:else}
          <RuleSequence
            rules={editing}
            {validity}
            favorites={[]}
            showFooter={false}
            title={selectedName}
            saveLabel={m.rename_save_confirm()}
            {canSave}
            submenuSide="left"
            onAdd={addRule}
            onUpdate={updateRule}
            onRemove={removeRule}
            onMove={moveRule}
            onSave={saveFavorite}
          />
        {/if}
      </div>
    </ResizablePane>
  </ResizablePaneGroup>
</div>
<ConfirmDialog
  bind:open={confirmOpen}
  title={m.favorites_unsaved_title()}
  description={m.favorites_unsaved_description()}
  cancelLabel={m.favorites_unsaved_cancel()}
  confirmLabel={m.favorites_unsaved_confirm()}
  onConfirm={confirmSwitch}
/>
{#if deleteTarget !== null}
  <ConfirmDialog
    bind:open={deleteOpen}
    title={m.favorites_delete_title()}
    description={m.favorites_delete_description({ name: deleteTarget })}
    cancelLabel={m.favorites_delete_cancel()}
    confirmLabel={m.favorites_delete_confirm()}
    onConfirm={confirmDelete}
  />
{/if}
