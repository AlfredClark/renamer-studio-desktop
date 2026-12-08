// 纯函数预览引擎：规则按序列顺序作用于主名，扩展名保持不变；非法正则整条跳过。
import type { FileItem, NameConflict, PreviewRow, RenameRule } from "./types";

/** 非法文件名字符：跨平台并集 */
const ILLEGAL_NAME_PATTERN = /[\\/:*?"<>|]/;

/** 是否含非法字符：跨平台并集 + 控制字符（0x00–0x1F） */
function hasIllegalChars(name: string): boolean {
  if (ILLEGAL_NAME_PATTERN.test(name)) {
    return true;
  }
  for (const char of name) {
    if ((char.codePointAt(0) ?? 0) < 0x20) {
      return true;
    }
  }
  return false;
}

/** 拆分主名与扩展名：无扩展或点开头无扩展名时扩展为空 */
export function splitStemExt(name: string): { stem: string; ext: string } {
  const dot = name.lastIndexOf(".");
  if (dot <= 0) {
    return { stem: name, ext: "" };
  }
  return { stem: name.slice(0, dot), ext: name.slice(dot) };
}

/** 拆分完整路径为目录与文件名，兼容两种分隔符 */
export function splitPath(path: string): { dir: string; name: string } {
  const trimmed = path.replace(/[\\/]+$/, "");
  const index = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"));
  if (index < 0) {
    return { dir: "", name: trimmed };
  }
  return { dir: trimmed.slice(0, index), name: trimmed.slice(index + 1) };
}

/** 正则串是否可编译 */
export function isRegexValid(pattern: string): boolean {
  try {
    new RegExp(pattern);
    return true;
  } catch {
    return false;
  }
}

/** 转义字面量为正则源码 */
function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** 查找替换：空查找串或非法正则时原样返回 */
function applyReplace(
  stem: string,
  find: string,
  replaceWith: string,
  useRegex: boolean,
  matchCase: boolean,
): string {
  if (find === "") {
    return stem;
  }
  const flags = matchCase ? "g" : "gi";
  try {
    const pattern = new RegExp(useRegex ? find : escapeRegExp(find), flags);
    return stem.replace(pattern, replaceWith);
  } catch {
    return stem;
  }
}

/** 大小写转换：首字母大写认空格、下划线、连横线、点为词界 */
function applyCase(stem: string, mode: "upper" | "lower" | "capitalize"): string {
  switch (mode) {
    case "upper":
      return stem.toUpperCase();
    case "lower":
      return stem.toLowerCase();
    case "capitalize":
      return stem.toLowerCase().replace(/(^|[ _\-.])[a-z]/g, (hit) => hit.toUpperCase());
  }
}

/** 左补零序号 */
function formatSerial(value: number, digits: number): string {
  return String(Math.max(0, Math.floor(value))).padStart(Math.max(1, Math.floor(digits)), "0");
}

/** 应用单条规则：序号按文件在列表中的位置取值 */
function applyRule(stem: string, rule: RenameRule, index: number): string {
  switch (rule.type) {
    case "replace":
      return applyReplace(stem, rule.find, rule.replaceWith, rule.useRegex, rule.matchCase);
    case "case":
      return applyCase(stem, rule.mode);
    case "serial": {
      const serial = formatSerial(rule.start + index * rule.step, rule.digits);
      return rule.position === "prefix"
        ? `${serial}${rule.separator}${stem}`
        : `${stem}${rule.separator}${serial}`;
    }
    case "affix":
      return rule.text === ""
        ? stem
        : rule.position === "prefix"
          ? `${rule.text}${stem}`
          : `${stem}${rule.text}`;
  }
}

/** 汇总预览名冲突：重名、空名、非法字符、仅大小写不同 */
function collectConflicts(previews: string[]): NameConflict[][] {
  const result: NameConflict[][] = previews.map(() => []);
  const exactCounts = new Map<string, number>();
  const foldedGroups = new Map<string, Set<string>>();
  for (const preview of previews) {
    exactCounts.set(preview, (exactCounts.get(preview) ?? 0) + 1);
    const folded = preview.toLowerCase();
    const group = foldedGroups.get(folded) ?? new Set<string>();
    group.add(preview);
    foldedGroups.set(folded, group);
  }
  previews.forEach((preview, index) => {
    const conflicts = result[index];
    if (preview === "") {
      conflicts.push("empty");
    }
    if (hasIllegalChars(preview)) {
      conflicts.push("illegal-chars");
    }
    if ((exactCounts.get(preview) ?? 0) > 1) {
      conflicts.push("duplicate");
    } else if ((foldedGroups.get(preview.toLowerCase())?.size ?? 0) > 1) {
      conflicts.push("case-only");
    }
  });
  return result;
}

/** 计算预览：启用的规则按序生效，序号按文件在列表中的位置取值 */
export function previewNames(files: FileItem[], rules: RenameRule[]): PreviewRow[] {
  const enabled = rules.filter((rule) => rule.enabled);
  const previews = files.map((file, fileIndex) => {
    const { stem, ext } = splitStemExt(file.name);
    const next = enabled.reduce((current, rule) => applyRule(current, rule, fileIndex), stem);
    return { file, stem: next, preview: next + ext };
  });
  const conflicts = collectConflicts(previews.map((item) => item.preview));
  return previews.map((item, index) => ({
    id: item.file.id,
    original: item.file.name,
    preview: item.preview,
    conflicts: item.stem === "" ? ["empty", ...conflicts[index]] : conflicts[index],
  }));
}
