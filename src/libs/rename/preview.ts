// 重命名相关纯工具：路径拆分。重命名语义（预览与执行）唯一真源是后端引擎，
// 本模块不做任何规则计算。

/** 拆分完整路径为目录与文件名，兼容两种分隔符 */
export function splitPath(path: string): { dir: string; name: string } {
  const trimmed = path.replace(/[\\/]+$/, "");
  const index = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"));
  if (index < 0) {
    return { dir: "", name: trimmed };
  }
  return { dir: trimmed.slice(0, index), name: trimmed.slice(index + 1) };
}
