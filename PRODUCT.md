# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

> 打包形态是桌面应用（Tauri v2 + 系统 WebView），但界面语言与设计基座是 Web（shadcn-svelte + Tailwind），不按任一移动端 OS 的原生设计语言适配。

## Users

**主要用户：需要批量整理文件的桌面用户**（摄影、设计、开发、文书、下载整理），文件量大、命名杂乱，需要可预览、可撤销的批量重命名。

- 场景：在 Windows / macOS / Linux 上选中一批文件，用复杂规则（序号、查找替换、正则、大小写、扩展名、元数据）批量重命名，执行前逐条预览，失误可回滚。
- 他们的任务：拖入或选择文件 → 组合规则 → 看预览 → 一键执行 → 必要时撤销。
- 附带角色：个人或小团队把本应用作为文件整理工作台，长期使用。

## Product Purpose

提供一个**可信的批量重命名工作台**：复杂规则组合、执行前完整预览、失败隔离与操作可追溯，桌面外壳（托盘、自启、窗口状态、单实例、深链、更新）与基础管道（命令链、主题、双语、崩溃兜底）全部可用。

成功 = 用户敢对真实文件批量执行：预览与实际一致、规则可复用、出错不丢文件。

## Positioning

**「先预览后执行」**——同类工具要么规则太弱（仅序号），要么直接执行无预览。Renamer Studio 把预览当作一等功能：任何规则组合都先算出新旧名对照，确认后才写盘。

## Operating Context

- **平台与分发**：仅桌面三平台（Windows / macOS / Linux），打包目标 deb / AppImage / rpm / app / dmg / msi / nsis；自动更新对接 GitHub Releases `latest.json`。
- **开发工作流**：`pnpm`（Node ≥ 26、pnpm@12.26.0）+ 锁定 Rust 工具链；日常入口 `pnpm tauri:dev` / `pnpm format` / `pnpm validate`；提交走 Conventional Commits（英文、小写），手动提交；CI（`ci.yml`）与发布（`release.yml`）已就位。
- **评估面**：README（en）+ `docs/README_zh-CN.md`、`docs/ARCHITECTURE.md` / `docs/WORKFLOW.md`，以及运行中的应用本身（`/`、`/settings`、`/about`）。

## Capabilities and Constraints

**已确认能力：**

- tauri-specta 类型安全命令链（`bindings.ts` 生成物 + 链式 API：`.value()` / `.result()` / `.success()` / `.failed()`；未注册的失败经 plugin-log 上报）。
- mode-watcher 明暗主题 + 11 套配色主题（含默认 neutral）（`data-color-theme`）；三套布局（tabs / sidebar / dashboard）；系统字体选择 + 字重 + 字号。
- 前端 Paraglide（en / zh-CN）+ 后端 rust-i18n 双轨国际化，唯一持久化点是后端 `config.json` 的 `locale`。
- 前端 ErrorBoundary + 后端 panic 钩子双崩溃兜底（兜底文件 `renamer_studio_crash.log`）。
- 首页批量重命名工作台：左栏操作序列（查找替换 / 添加字符 / 序号编号 / 删除裁剪 / 字符转换 / 动态数值）+ 右栏文件列表（拖放或系统对话框加入）+ 实时预览与冲突标记，面板比例持久化；真写盘待后端阶段接入。
- 桌面外壳：无边框窗口 + 自绘标题栏、系统托盘（`renamer-studio-tray`）、关闭行为（prompt / exit / minimize_to_tray）、开机自启、窗口状态恢复、单实例聚焦 + 深链转发（`renamer-studio://`）、显示应用全局快捷键、更新检查（120s 超时）。

**规划中（尚未实现）：**

- 真写盘执行与撤销、失败隔离与回滚。
- 规则预设存取、EXIF / 音频元数据规则。
- 文件选择对话框（当前仅支持窗口拖放加入）。

**约束：**

- 许可证 GPL-3.0-only（闭源分发前必须评估传染性义务）；作者 Alfred Clark。
- 语言仅 en / zh-CN 两个（`Locale` 枚举，禁裸 string；繁体归 zh-CN）。
- 生成物禁手改：`bindings.ts` 只经 `cargo test` 重生成，`paraglide/` 只经 `pnpm i18n:compile`。
- 文件写操作必须经后端 `PathBuf` / Tauri `app.path()` 解析，禁止字符串拼接路径；批量执行前必须预览，失败逐条隔离。
- `AGENTS.md` 的安全红线与架构不变量为最高效力规则，任何产品改动不得触碰。

**未决事实：**

- 移动端（iOS / Android）：当前仅桌面三平台，不承诺移动端可迁移；如要扩展需单独确认。

## Brand Commitments

- 名称：仓库 / 包名 `renamer-studio-desktop`，展示名 `Renamer Studio`。
- 视觉保持中性工具风：石墨灰基座、无品牌色插画，图标为重命名主题标识，页脚只留版权行（`© {year} Alfred Clark. All rights reserved`）。
- 声音与语气：技术、精确、直接；README 英文为主 + 简体中文镜像（`docs/README_zh-CN.md`），文档中的术语与代码标识符保留英文。
- 字体：Geist Variable 为默认界面字体（可被用户系统字体偏好覆盖）。

## Evidence on Hand

- `README.md` + `docs/README_zh-CN.md`：简介与快速开始（详细功能随产品落地后补充）。
- `docs/ARCHITECTURE.md`（结构、分层、设计不变量）与 `docs/WORKFLOW.md`（命令契约、i18n、CI、验证矩阵）。
- 运行中的应用本身（`/`、`/settings`、`/about`）与自动化测试（前端 vitest + 后端 cargo test）。
- **不存在且禁止编造**：用户评价、采用数据（star / 下载量）、客户案例、性能基准、企业背书。

## Product Principles

1. **预览优先**：任何写盘操作先给完整对照，不做静默批量修改。
2. **生产级接线**：能力以真实可用的接线存在，而不是文档承诺；示例代码不占主线。
3. **页面即证据**：`/`、`/settings`、`/about` 改动后必须仍然真实可用、可被截图取证；不为观感牺牲真实性。
4. **桌面三平台为准**：一切设计决策以 Windows / macOS / Linux 桌面使用场景为前提，除非另行确认扩展移动端。
5. **规则优先于便利**：`AGENTS.md` 的安全红线与架构不变量高于局部实现便利；生成物、门禁、配置唯一来源不因产品需求绕过。

## Accessibility & Inclusion

- 双语（en / zh-CN）为产品级要求，任何界面文案改动必须同步两份。
- 界面字体族 / 字重 / 字号为用户可调项，须保留可用性；自绘无边框标题栏必须保持窗口控制可识别可操作。
- 危险操作（批量执行、覆盖、撤销）走确认弹窗 + 成功/失败 Toast，文案必须双语齐备。
