<script lang="ts">
  // 规则参数表单：常规与正则查找共用查找替换输入与区分大小写开关；
  // 可用性由后端预览报告给出（非法正则 / 不支持的替换符），前端不再自行校验。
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
{/if}
