<script lang="ts">
  // 规则参数表单：按规则类型切换输入项，改动经 onUpdate 回传整条规则。
  import { Button } from "#components/shadcn-svelte/button";
  import { Input } from "#components/shadcn-svelte/input";
  import { Switch } from "#components/shadcn-svelte/switch";
  import { m } from "#libs/i18n/paraglide/messages";
  import { isRegexValid } from "#libs/rename/preview";
  import type { RenameRule } from "#libs/rename/types";

  interface Props {
    rule: RenameRule;
    onUpdate: (rule: RenameRule) => void;
  }

  let { rule, onUpdate }: Props = $props();

  /** 数字输入回落：非法输入保持旧值 */
  function toNumber(raw: string, fallback: number): number {
    const value = Number(raw);
    return Number.isFinite(value) ? Math.floor(value) : fallback;
  }
</script>

{#if rule.type === "replace"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_find()}
      <Input
        value={rule.find}
        oninput={(event) => onUpdate({ ...rule, find: event.currentTarget.value })}
      />
    </label>
    <label class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_replace_with()}
      <Input
        value={rule.replaceWith}
        oninput={(event) => onUpdate({ ...rule, replaceWith: event.currentTarget.value })}
      />
    </label>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs text-muted-foreground">{m.rename_use_regex()}</span>
      <Switch
        checked={rule.useRegex}
        onCheckedChange={(useRegex) => onUpdate({ ...rule, useRegex })}
        aria-label={m.rename_use_regex()}
      />
    </div>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs text-muted-foreground">{m.rename_match_case()}</span>
      <Switch
        checked={rule.matchCase}
        onCheckedChange={(matchCase) => onUpdate({ ...rule, matchCase })}
        aria-label={m.rename_match_case()}
      />
    </div>
    {#if rule.useRegex && rule.find !== "" && !isRegexValid(rule.find)}
      <p class="text-xs text-destructive">{m.rename_invalid_regex()}</p>
    {/if}
  </div>
{:else if rule.type === "case"}
  <div class="flex flex-col gap-1 text-xs text-muted-foreground">
    {m.rename_case_mode()}
    <div class="flex gap-1">
      <Button
        class="flex-1"
        variant={rule.mode === "upper" ? "default" : "outline"}
        size="sm"
        onclick={() => onUpdate({ ...rule, mode: "upper" })}
      >
        {m.rename_case_upper()}
      </Button>
      <Button
        class="flex-1"
        variant={rule.mode === "lower" ? "default" : "outline"}
        size="sm"
        onclick={() => onUpdate({ ...rule, mode: "lower" })}
      >
        {m.rename_case_lower()}
      </Button>
      <Button
        class="flex-1"
        variant={rule.mode === "capitalize" ? "default" : "outline"}
        size="sm"
        onclick={() => onUpdate({ ...rule, mode: "capitalize" })}
      >
        {m.rename_case_capitalize()}
      </Button>
    </div>
  </div>
{:else if rule.type === "serial"}
  <div class="flex flex-col gap-2">
    <div class="grid grid-cols-3 gap-2">
      <label class="flex flex-col gap-1 text-xs text-muted-foreground">
        {m.rename_start()}
        <Input
          type="number"
          value={rule.start}
          oninput={(event) =>
            onUpdate({ ...rule, start: toNumber(event.currentTarget.value, rule.start) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs text-muted-foreground">
        {m.rename_step()}
        <Input
          type="number"
          value={rule.step}
          oninput={(event) =>
            onUpdate({ ...rule, step: toNumber(event.currentTarget.value, rule.step) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs text-muted-foreground">
        {m.rename_digits()}
        <Input
          type="number"
          value={rule.digits}
          min={1}
          oninput={(event) =>
            onUpdate({
              ...rule,
              digits: Math.max(1, toNumber(event.currentTarget.value, rule.digits)),
            })}
        />
      </label>
    </div>
    <div class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_position()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.position === "prefix" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, position: "prefix" })}
        >
          {m.rename_position_prefix()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.position === "suffix" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, position: "suffix" })}
        >
          {m.rename_position_suffix()}
        </Button>
      </div>
    </div>
    <label class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_separator()}
      <Input
        value={rule.separator}
        oninput={(event) => onUpdate({ ...rule, separator: event.currentTarget.value })}
      />
    </label>
  </div>
{:else if rule.type === "affix"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_position()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.position === "prefix" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, position: "prefix" })}
        >
          {m.rename_position_prefix()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.position === "suffix" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, position: "suffix" })}
        >
          {m.rename_position_suffix()}
        </Button>
      </div>
    </div>
    <label class="flex flex-col gap-1 text-xs text-muted-foreground">
      {m.rename_text()}
      <Input
        value={rule.text}
        oninput={(event) => onUpdate({ ...rule, text: event.currentTarget.value })}
      />
    </label>
  </div>
{/if}
