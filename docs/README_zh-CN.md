[English](../README.md) | 简体中文

# Renamer Studio

先预览后执行的桌面批量重命名工作台，支持 Windows / macOS / Linux

选入文件 → 组合规则 → 逐条核对新名 → 一键执行

## 主要功能

- 重命名工作台：规则序列（查找替换 / 添加字符 / 序号编号 / 删除裁剪 / 字符转换 / 动态数值），可开关可排序，后端实时预览与冲突标记，确认后执行、失败逐条隔离
- 文件加入：窗口拖放或系统文件对话框，自动去重
- 常用规则：保存当前规则，在常用页导入与管理
- 外观可调：明暗主题、11 套配色、tabs / sidebar / dashboard 三种布局、字体族 / 字重 / 字号
- 桌面集成：无边框自绘标题栏、托盘、关闭行为、自启、窗口状态恢复、单实例与 `renamer-studio://` 深链、经 GitHub Releases 自动更新
- 双语：English / 简体中文，可在设置中切换

## 快速开始

需要 Node >= 26.15.0 < 27、pnpm@12.29.0 与锁定的 Rust 工具链

```bash
pnpm install
pnpm tauri:dev
pnpm validate
```

## 技术栈

Tauri v2 + SvelteKit 2 + Svelte 5 + Tailwind CSS v4 + shadcn-svelte + Paraglide

## 文档

- [架构说明](ARCHITECTURE.md)
- [工作流说明](WORKFLOW.md)

## 许可证

GPL-3.0-only，见 [LICENSE](../LICENSE)
