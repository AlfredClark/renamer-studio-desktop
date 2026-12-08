// 文件选择封装：经 dialog 插件打开系统文件选择框，多选、仅文件。
// 用户取消返回空数组；调用方按空结果直接返回，无需分支。
import { open } from "@tauri-apps/plugin-dialog";

/** 打开系统文件选择框，返回选中的完整路径；取消时返回空数组 */
export async function pickFiles(): Promise<string[]> {
  const selected = await open({ multiple: true, directory: false });
  if (selected === null) {
    return [];
  }
  return Array.isArray(selected) ? selected : [selected];
}
