<script lang="ts">
  // 规则参数表单：查找类共用查找替换输入与区分大小写开关，前后缀共用文本输入，
  // 插入为位置 + 文本；可用性由后端预览报告给出，前端不再自行校验。
  import { Button } from "#components/shadcn-svelte/button";
  import { Input } from "#components/shadcn-svelte/input";
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
  } from "#components/shadcn-svelte/select";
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

  /** 下拉选项值白名单：bits-ui 回传 string，按白名单收窄后才提交 */
  const CASE_MODES = ["upper", "lower", "toggle", "capitalize", "title"] as const;
  const PINYIN_FORMATS = ["lower", "upper", "each", "first"] as const;

  /** 动态模板预设占位符：一键插入光标处 */
  const DYNAMIC_PRESETS = [
    "{now}",
    "{now:%Y%m%d}",
    "{mtime}",
    "{mtime:%Y%m%d}",
    "{size}",
    "{size:auto}",
    "{ext}",
    "{parent}",
  ] as const;

  /** 模板输入框引用：预设按钮在光标处插入 */
  let templateRef: HTMLInputElement | null = $state(null);

  /** 预设占位符插入：有光标则插在光标处，否则追加到末尾，之后恢复焦点与光标 */
  function insertPreset(preset: string, current: string, apply: (next: string) => void): void {
    const element = templateRef;
    const start = element?.selectionStart ?? current.length;
    const end = element?.selectionEnd ?? start;
    const next = `${current.slice(0, start)}${preset}${current.slice(end)}`;
    apply(next);
    const cursor = start + preset.length;
    requestAnimationFrame(() => {
      element?.focus();
      element?.setSelectionRange(cursor, cursor);
    });
  }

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
{:else if rule.type === "chinese-convert"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_chinese_direction()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.direction === "to-traditional" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, direction: "to-traditional" })}
        >
          {m.rename_chinese_s2t()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.direction === "to-simplified" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, direction: "to-simplified" })}
        >
          {m.rename_chinese_t2s()}
        </Button>
      </div>
    </div>
  </div>
{:else if rule.type === "case-convert"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_case_mode()}
      <Select
        type="single"
        value={rule.mode}
        items={[
          { value: "upper", label: m.rename_case_upper() },
          { value: "lower", label: m.rename_case_lower() },
          { value: "toggle", label: m.rename_case_toggle() },
          { value: "capitalize", label: m.rename_case_capitalize() },
          { value: "title", label: m.rename_case_title() },
        ]}
        onValueChange={(mode) => {
          const next = CASE_MODES.find((option) => option === mode);
          if (next !== undefined) onUpdate({ ...rule, mode: next });
        }}
      >
        <SelectTrigger class="w-full" aria-label={m.rename_case_mode()}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="upper">{m.rename_case_upper()}</SelectItem>
          <SelectItem value="lower">{m.rename_case_lower()}</SelectItem>
          <SelectItem value="toggle">{m.rename_case_toggle()}</SelectItem>
          <SelectItem value="capitalize">{m.rename_case_capitalize()}</SelectItem>
          <SelectItem value="title">{m.rename_case_title()}</SelectItem>
        </SelectContent>
      </Select>
    </div>
  </div>
{:else if rule.type === "width-convert"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_width_direction()}
      <div class="flex gap-1">
        <Button
          class="flex-1"
          variant={rule.mode === "to-half" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, mode: "to-half" })}
        >
          {m.rename_width_to_half()}
        </Button>
        <Button
          class="flex-1"
          variant={rule.mode === "to-full" ? "default" : "outline"}
          size="sm"
          onclick={() => onUpdate({ ...rule, mode: "to-full" })}
        >
          {m.rename_width_to_full()}
        </Button>
      </div>
    </div>
  </div>
{:else if rule.type === "pinyin-convert"}
  <div class="flex flex-col gap-2">
    <div class="flex flex-col gap-1 text-xs">
      {m.rename_pinyin_format()}
      <Select
        type="single"
        value={rule.format}
        items={[
          { value: "lower", label: m.rename_pinyin_lower() },
          { value: "upper", label: m.rename_pinyin_upper() },
          { value: "each", label: m.rename_pinyin_each() },
          { value: "first", label: m.rename_pinyin_first() },
        ]}
        onValueChange={(format) => {
          const next = PINYIN_FORMATS.find((option) => option === format);
          if (next !== undefined) onUpdate({ ...rule, format: next });
        }}
      >
        <SelectTrigger class="w-full" aria-label={m.rename_pinyin_format()}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="lower">{m.rename_pinyin_lower()}</SelectItem>
          <SelectItem value="upper">{m.rename_pinyin_upper()}</SelectItem>
          <SelectItem value="each">{m.rename_pinyin_each()}</SelectItem>
          <SelectItem value="first">{m.rename_pinyin_first()}</SelectItem>
        </SelectContent>
      </Select>
    </div>
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_pinyin_separator()}
      <Input
        value={rule.separator}
        placeholder={m.rename_pinyin_separator_placeholder()}
        oninput={(event) => onUpdate({ ...rule, separator: event.currentTarget.value })}
      />
    </label>
  </div>
{:else if rule.type === "insert-dynamic" || rule.type === "replace-dynamic"}
  <div class="flex flex-col gap-2">
    <label class="flex flex-col gap-1 text-xs">
      {m.rename_dynamic_template()}
      <Input
        bind:ref={templateRef}
        value={rule.template}
        placeholder={m.rename_dynamic_template_placeholder()}
        oninput={(event) => onUpdate({ ...rule, template: event.currentTarget.value })}
      />
    </label>
    <div class="flex flex-wrap gap-1">
      {#each DYNAMIC_PRESETS as preset (preset)}
        <Button
          variant="outline"
          size="sm"
          onclick={() =>
            insertPreset(preset, rule.template, (template) => onUpdate({ ...rule, template }))}
        >
          {preset}
        </Button>
      {/each}
    </div>
    {#if rule.type === "insert-dynamic"}
      <label class="flex flex-col gap-1 text-xs">
        {m.rename_insert_position()}
        <Input
          type="number"
          value={rule.position}
          oninput={(event) =>
            onUpdate({ ...rule, position: toNumber(event.currentTarget.value, rule.position) })}
        />
      </label>
      <p class="text-xs text-muted-foreground">{m.rename_insert_position_hint()}</p>
    {/if}
    <p class="text-xs text-muted-foreground">{m.rename_dynamic_template_hint()}</p>
    {#if validity && !validity.valid}
      <p class="text-xs text-destructive">{m.rename_dynamic_invalid_template()}</p>
    {/if}
  </div>
{/if}
