// 常用操作的前端内存态：后端 APPDATA/favorites/ 是唯一权威，读写一律经 commands 链。
// 挂载时加载一次（启动即读），刷新按钮与保存成功后显式重载。
import commands from "#libs/commands";
import { reportCommandFailure } from "#libs/commands/cores";
import type { Favorite, FavoriteMeta } from "#libs/commands/types";

/** 跨页面共享的常用状态；首帧水合前为 `null`，失败时置 `failed` */
export const favoriteState = $state<{
  metas: FavoriteMeta[] | null;
  details: Favorite[] | null;
  failed: boolean;
}>({ metas: null, details: null, failed: false });

/** 加载常用列表与详情；两条都成功才回写（保持一致），失败只上报不抛错 */
export async function loadFavorites(): Promise<void> {
  const metas = await commands.listFavorites().result();
  if (metas.status === "error") {
    reportCommandFailure("[favorites] 加载常用失败", metas.error);
    favoriteState.failed = true;
    return;
  }
  const details = await commands.listFavoriteDetails().result();
  if (details.status === "error") {
    reportCommandFailure("[favorites] 加载常用失败", details.error);
    favoriteState.failed = true;
    return;
  }
  favoriteState.metas = metas.data;
  favoriteState.details = details.data;
  favoriteState.failed = false;
}

/** 刷新常用：重载并返回是否成功，供刷新按钮提示 */
export async function refreshFavorites(): Promise<boolean> {
  await loadFavorites();
  return !favoriteState.failed;
}

/** 删除指定常用及其文件；不存在返回假（幂等），失败上报并返回假 */
export async function deleteFavorite(name: string): Promise<boolean> {
  const result = await commands.deleteFavorite(name).result();
  if (result.status === "error" || !result.data) {
    if (result.status === "error") {
      reportCommandFailure("[favorites] 删除常用失败", result.error);
    }
    return false;
  }
  return true;
}

/** 按名查找常用详情；缺失返回 `undefined`，由调用方提示 */
export function findFavorite(name: string): Favorite | undefined {
  return favoriteState.details?.find((item) => item.name === name);
}
