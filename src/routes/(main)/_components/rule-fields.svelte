<script lang="ts">
  // 规则参数表单：查找类共用查找替换输入与区分大小写开关，前后缀共用文本输入，
  // 插入为位置 + 文本；可用性由后端预览报告给出，前端不再自行校验。
  import { Button } from "#components/shadcn-svelte/button";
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
{:else if rule.type === "serial-number"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_serial_format()}
      <Input
        value={rule.format}
        placeholder={m.rename_serial_format_placeholder()}
        oninput={(event) => onUpdate({ ...rule, format: event.currentTarget.value })}
      />
    </label>
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_start()}
        <Input
          type="number"
          value={rule.start}
          oninput={(event) =>
            onUpdate({ ...rule, start: toNumber(event.currentTarget.value, rule.start) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_step()}
        <Input
          type="number"
          value={rule.step}
          oninput={(event) =>
            onUpdate({ ...rule, step: toNumber(event.currentTarget.value, rule.step) })}
        />
      </label>
    </div>
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_digits()}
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
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_insert_position()}
        <Input
          type="number"
          value={rule.position}
          oninput={(event) =>
            onUpdate({ ...rule, position: toNumber(event.currentTarget.value, rule.position) })}
        />
      </label>
    </div>
    <p class="text-xs text-muted-foreground">{m.rename_insert_position_hint()}</p>
  </div>
{:else if rule.type === "serial-replace"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_serial_format()}
      <Input
        value={rule.format}
        placeholder={m.rename_serial_format_placeholder()}
        oninput={(event) => onUpdate({ ...rule, format: event.currentTarget.value })}
      />
    </label>
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_start()}
        <Input
          type="number"
          value={rule.start}
          oninput={(event) =>
            onUpdate({ ...rule, start: toNumber(event.currentTarget.value, rule.start) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_step()}
        <Input
          type="number"
          value={rule.step}
          oninput={(event) =>
            onUpdate({ ...rule, step: toNumber(event.currentTarget.value, rule.step) })}
        />
      </label>
    </div>
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_serial_digits()}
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
  </div>
{:else if rule.type === "serial-pad"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_serial_pad_target()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.target === "trailing" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, target: "trailing" })}
        >
          {m.rename_serial_pad_trailing()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.target === "leading" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, target: "leading" })}
        >
          {m.rename_serial_pad_leading()}
        </Button>
      </div>
    </div>
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_serial_digits()}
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
{:else if rule.type === "find-delete"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_find_mode()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.mode === "text" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, mode: "text" })}
        >
          {m.rename_find_mode_text()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.mode === "regex" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, mode: "regex" })}
        >
          {m.rename_find_mode_regex()}
        </Button>
      </div>
    </div>
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_find()}
      <Input
        value={rule.content}
        placeholder={rule.mode === "regex"
          ? m.rename_regex_find_placeholder()
          : m.rename_find_placeholder()}
        oninput={(event) => onUpdate({ ...rule, content: event.currentTarget.value })}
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
    {/if}
  </div>
{:else if rule.type === "range-delete" || rule.type === "range-keep"}
  <div class="flex flex-col gap-2">
    <div class="grid grid-cols-2 gap-2">
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_range_start()}
        <Input
          type="number"
          value={rule.start}
          oninput={(event) =>
            onUpdate({ ...rule, start: toNumber(event.currentTarget.value, rule.start) })}
        />
      </label>
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_range_end()}
        <Input
          type="number"
          value={rule.end}
          oninput={(event) =>
            onUpdate({ ...rule, end: toNumber(event.currentTarget.value, rule.end) })}
        />
      </label>
    </div>
    <p class="text-xs text-muted-foreground">{m.rename_range_hint()}</p>
  </div>
{:else if rule.type === "type-delete"}
  <div class="flex flex-col gap-2">
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_type_digits()}</span>
      <Switch
        checked={rule.digits}
        onCheckedChange={(digits) => onUpdate({ ...rule, digits })}
        aria-label={m.rename_type_digits()}
      />
    </div>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_type_letters()}</span>
      <Switch
        checked={rule.letters}
        onCheckedChange={(letters) => onUpdate({ ...rule, letters })}
        aria-label={m.rename_type_letters()}
      />
    </div>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_type_whitespace()}</span>
      <Switch
        checked={rule.whitespace}
        onCheckedChange={(whitespace) => onUpdate({ ...rule, whitespace })}
        aria-label={m.rename_type_whitespace()}
      />
    </div>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_type_symbols()}</span>
      <Switch
        checked={rule.symbols}
        onCheckedChange={(symbols) => onUpdate({ ...rule, symbols })}
        aria-label={m.rename_type_symbols()}
      />
    </div>
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs">{m.rename_type_chinese()}</span>
      <Switch
        checked={rule.chinese}
        onCheckedChange={(chinese) => onUpdate({ ...rule, chinese })}
        aria-label={m.rename_type_chinese()}
      />
    </div>
  </div>
{/if}
