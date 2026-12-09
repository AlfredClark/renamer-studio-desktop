<script lang="ts">
  // 规则参数表单：查找类共用查找替换输入与区分大小写开关，前后缀共用文本输入，
  // 插入为位置 + 文本；可用性由后端预览报告给出，前端不再自行校验。
  import { Input } from "#components/shadcn-svelte/input";
  import { Switch } from "#components/shadcn-svelte/switch";
  import { m } from "#libs/i18n/paraglide/messages";
  import type { RenameRule, RuleValidity } from "#libs/rename/types";

  interface Props {
    rule: RenameRule;
    /** 后端给出的可用性；缺失时视为可用（首个预览返回前不误报） */
    validity: RuleValidity | undefined;
    onUpdate: (rule: RenameRule) => void;
  }

  let { rule, validity, onUpdate }: Props = $props();

  /** 数字输入回落：非法输入保持旧值，小数向下取整 */
  function toNumber(raw: string, fallback: number): number {
    const value = Number(raw);
    return Number.isFinite(value) ? Math.floor(value) : fallback;
  }
</script>

{#if rule.type === "plain-replace" || rule.type === "regex-replace"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_find()}
      <Input
        value={rule.find}
        placeholder={rule.type === "regex-replace"
          ? m.rename_regex_find_placeholder()
          : m.rename_find_placeholder()}
        oninput={(event) => onUpdate({ ...rule, find: event.currentTarget.value })}
      />
    </label>
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_replace_with()}
      <Input
        value={rule.replaceWith}
        placeholder={rule.type === "regex-replace"
          ? m.rename_regex_replace_with_placeholder()
          : m.rename_replace_with_placeholder()}
        oninput={(event) => onUpdate({ ...rule, replaceWith: event.currentTarget.value })}
      />
    </label>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_match_case()}</span>
      <Switch
        checked={rule.matchCase}
        onCheckedChange={(matchCase) => onUpdate({ ...rule, matchCase })}
        aria-label={m.rename_match_case()}
      />
    </div>
    {#if validity && !validity.valid}
      <p class="text-xs text-destructive">{m.rename_invalid_regex()}</p>
    {:else if validity?.unsupportedReplacement}
      <p class="text-xs text-destructive">{m.rename_unsupported_replacement()}</p>
    {/if}
  </div>
{:else if rule.type === "add-prefix" || rule.type === "add-suffix"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_text()}
      <Input
        value={rule.text}
        placeholder={m.rename_affix_placeholder()}
        oninput={(event) => onUpdate({ ...rule, text: event.currentTarget.value })}
      />
    </label>
  </div>
{:else if rule.type === "insert-text"}
  <div class="flex flex-col gap-2">
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_insert_position()}
        <Input
          type="number"
          value={rule.position}
          oninput={(event) =>
            onUpdate({ ...rule, position: toNumber(event.currentTarget.value, rule.position) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_text()}
        <Input
          value={rule.text}
          placeholder={m.rename_affix_placeholder()}
          oninput={(event) => onUpdate({ ...rule, text: event.currentTarget.value })}
        />
      </label>
    </div>
    <p class="text-xs text-muted-foreground">{m.rename_insert_position_hint()}</p>
  </div>
{/if}
