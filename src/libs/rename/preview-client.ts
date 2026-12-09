// 后端预览客户端：尾缘防抖 + 序号守卫。预览语义唯一真源是后端引擎，
// 本模块只负责调用节奏：打字时合并请求，过期响应直接丢弃，调用方按返回顺序结算。
import commands from "#libs/commands";
import { reportCommandFailure } from "#libs/commands/cores";
import type { FileItem, PreviewReport, RenameRule } from "./types";

/** 输入防抖时长：平衡打字跟手度与 IPC 开销 */
export const PREVIEW_DEBOUNCE_MS = 200;

/** 预览回调：成功收报告，失败收原因；两者都不应抛错 */
export interface PreviewCallbacks {
  /** 收到最新预览报告 */
  onReport: (report: PreviewReport) => void;
  /** 预览失败（IPC 错误或后端错误） */
  onError: (error: unknown) => void;
}

/** 创建预览客户端：同一时刻最多只有一个在途请求生效 */
export function createPreviewClient(
  { onReport, onError }: PreviewCallbacks,
  debounceMs = PREVIEW_DEBOUNCE_MS,
): {
  request: (files: FileItem[], rules: RenameRule[], immediate?: boolean) => void;
  dispose: () => void;
} {
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** 已发出的序号 */
  let sent = 0;
  /** 已结算的序号 */
  let settled = 0;

  /** 发送一次预览：只结算最新序号，过期响应丢弃 */
  async function fire(snapshotSeq: number, files: FileItem[], rules: RenameRule[]): Promise<void> {
    const result = await commands.previewNames(files, rules).result();
    if (snapshotSeq <= settled) {
      return;
    }
    settled = snapshotSeq;
    try {
      if (result.status === "ok") {
        onReport(result.data);
      } else {
        onError(result.error);
      }
    } catch (error) {
      reportCommandFailure("[rename] 预览回调失败", error);
    }
  }

  /** 请求预览：尾缘防抖，快照调用时数据；结构性变更传 `immediate` 跳过等待 */
  function request(files: FileItem[], rules: RenameRule[], immediate = false): void {
    sent += 1;
    const snapshotSeq = sent;
    const snapshotFiles = [...files];
    const snapshotRules = [...rules];
    if (timer !== undefined) {
      clearTimeout(timer);
    }
    timer = setTimeout(
      () => {
        void fire(snapshotSeq, snapshotFiles, snapshotRules);
      },
      immediate ? 0 : debounceMs,
    );
  }

  /** 卸载时清掉挂起的定时器，避免已销毁组件被结算 */
  function dispose(): void {
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
  }

  return { request, dispose };
}
