// 文件列表宽纯函数：百分比权重模型的换算、钳制与模板生成，供分隔条拖拽使用。
// 百分比而非像素：窗口缩放时自动适应，无需监听尺寸变化。

/** 排序键：原名按文件名排，路径按目录排 */
export type SortKey = "name" | "path";

/** 排序方向 */
export type SortOrder = "asc" | "desc";

/** 文件列表排序状态：空表示加入顺序 */
export interface FileListSort {
  key: SortKey;
  order: SortOrder;
}

/** 列宽权重：三列之和为 100 */
export interface ColumnWidths {
  /** 原名列权重 */
  name: number;
  /** 路径列权重（路径列隐藏时忽略） */
  path: number;
  /** 预览列权重 */
  preview: number;
}

/** 列标识 */
export type ColumnKey = keyof ColumnWidths;

/** 分隔条标识：名称即其左右两侧列 */
export type DividerId = "name-path" | "path-preview" | "name-preview";

/** 默认列宽 */
export const DEFAULT_COLUMN_WIDTHS: ColumnWidths = { name: 32, path: 23, preview: 45 };

/** 列最小像素宽：拖拽钳制用 */
export const MIN_COLUMN_PX = 80;

/** 列宽存储键：统一 `app.` 前缀 */
export const WIDTHS_STORAGE_KEY = "app.file-list-widths";

/** 路径列显隐存储键 */
export const SHOW_PATH_STORAGE_KEY = "app.file-list-show-path";

/** 保留一位小数，避免浮点尘埃进模板 */
function round1(value: number): number {
  return Math.round(value * 10) / 10;
}

/** 归一化到总和 100；非法回落默认 */
export function normalizeWidths(widths: ColumnWidths): ColumnWidths {
  const total = widths.name + widths.path + widths.preview;
  if (!Number.isFinite(total) || total <= 0) {
    return { ...DEFAULT_COLUMN_WIDTHS };
  }
  const scale = 100 / total;
  return {
    name: round1(widths.name * scale),
    path: round1(widths.path * scale),
    preview: round1(widths.preview * scale),
  };
}

/** 按差值调一对列宽并钳制，对子和不变；容器过窄时原样返回 */
export function adjustPair(
  left: number,
  right: number,
  delta: number,
  min: number,
): [number, number] {
  const total = left + right;
  if (!Number.isFinite(total) || total <= min * 2) {
    return [left, right];
  }
  const next = Math.min(Math.max(left + delta, min), total - min);
  return [round1(next), round1(total - next)];
}

/** 模板字符串：表头与每行共用，分隔条各占 8px，操作列固定 */
export function templateFor(widths: ColumnWidths, showPath: boolean): string {
  const name = `minmax(0,${widths.name}fr)`;
  const preview = `minmax(0,${widths.preview}fr)`;
  if (!showPath) {
    return `${name} 8px ${preview} auto`;
  }
  return `${name} 8px minmax(0,${widths.path}fr) 8px ${preview} auto`;
}

/** 解析存量：非法回落空，由调用方取默认 */
export function parseStoredWidths(raw: string | null): ColumnWidths | null {
  if (raw === null) {
    return null;
  }
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== "object" || parsed === null) {
      return null;
    }
    const { name, path, preview } = parsed as Record<string, unknown>;
    if (typeof name !== "number" || typeof path !== "number" || typeof preview !== "number") {
      return null;
    }
    if (![name, path, preview].every((value) => Number.isFinite(value) && value > 0)) {
      return null;
    }
    return normalizeWidths({ name, path, preview });
  } catch {
    return null;
  }
}

/** 序列化存量 */
export function serializeWidths(widths: ColumnWidths): string {
  return JSON.stringify(widths);
}
