English | [简体中文](docs/README_zh-CN.md)

# Renamer Studio

Preview-first batch rename workbench for Windows / macOS / Linux

Select files → combine rules → review every new name → apply once

## Features

- Rename workbench: rule sequence (find & replace / affix / numbering / remove & trim / text conversion / dynamic values) with enable and reorder, live backend preview and conflict markers, confirmed apply with per-file failure isolation
- File intake: window drag-drop or system file dialog, deduplicated
- Favorites: save current rules, import and manage them on the favorites page
- Appearance: light / dark, 11 color themes, tabs / sidebar / dashboard layouts, font family / weight / size
- Desktop integration: frameless custom title bar, tray, close behavior, autostart, window state restore, single instance with `renamer-studio://` deep links, updater via GitHub Releases
- Bilingual: English / 简体中文, switchable in settings

## Quickstart

Requires Node >= 26.15.0 < 27, pnpm@12.29.0, and the pinned Rust toolchain

```bash
pnpm install
pnpm tauri:dev
pnpm validate
```

## Tech stack

Tauri v2 + SvelteKit 2 + Svelte 5 + Tailwind CSS v4 + shadcn-svelte + Paraglide

## Docs

- [Architecture](docs/ARCHITECTURE.md)
- [Workflow](docs/WORKFLOW.md)

## License

GPL-3.0-only, see [LICENSE](LICENSE)
