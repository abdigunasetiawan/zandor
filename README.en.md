<div align="center">

<img src=".github/assets/logo.svg" alt="Zandor logo" width="96" height="96">

# Zandor

[Bahasa Indonesia](README.md) · **English**

A native desktop *agentic harness* (Rust + GPUI) for coding and everyday work with any AI.

</div>

<p align="center">
  <img src=".github/assets/hero.png" alt="Zandor" width="100%">
</p>

<p align="center">
  <a href="https://github.com/abdigunasetiawan/zandor/releases/latest/download/Zandor-Setup.exe"><img src="https://img.shields.io/github/v/release/abdigunasetiawan/zandor?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTAgMy40IDkuOCAydjkuNUgwek0xMSAxLjggMjQgMHYxMS40SDExek0wIDEyLjZoOS44VjIyTDAgMjAuNnpNMTEgMTIuNmgxM1YyNGwtMTMtMS44eiIvPjwvc3ZnPg%3D%3D&label=Download%20Zandor%20for%20Windows&color=111111&labelColor=000000" alt="Download" height="44"></a>
</p>

---

## What is Zandor?

Zandor is a desktop app for vibecoders and knowledge workers who use many AIs at once. It does not lock you into a single
vendor: bring your own API keys (BYOK), use local models, or sign in with a provider account. One window handles many
projects and sessions in parallel.

The main app has been rewritten as a **native Rust GPUI** application (`apps/desktop-gpui`). The old
Tauri/React version (`apps/desktop`, `packages/*`) is frozen as a parity reference and a source of strings/demos.

### Key features

- **Five panels** you can open/close: Sidebar, Chat, Documents, Tools (terminal, files, etc.), and Browser.
- **Multi-provider, multi-project:** the [opencode](https://github.com/sst/opencode) engine (pinned in `engine.json`)
  plus ACP agents (e.g. Claude, Codex) as first-class citizens.
- **Multi-agent Orchestrator mode:** a main session delegates tasks to child agents (Planner/Coder/Reviewer/Tester),
  optionally in separate git worktrees.
- **Browser agent:** agents can read and operate web pages, with confirmation for risky actions and DPAPI-encrypted
  secrets.
- **Usage:** cost, tokens, quotas, and activity per model/project/session.
- **Own design system:** light/dark themes, Solid/Glass surface styles, Indonesian + English i18n, keyboard-first.
- **Auto-update** via GitHub Releases with signed installers.

> Platform: **Windows first**. macOS/Linux support is planned.

## Screenshots

<table>
  <tr>
    <td colspan="2"><img src=".github/assets/screenshots/semua-panel.png" alt="Zandor with the Chat, Documents, and Browser panels open side by side"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/beranda.png" alt="New chat home with model picker and access mode"></td>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/jelaskan-project.png" alt="An agent explaining the currently opened project"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/render-markdown.png" alt="Rich rendering: Markdown, nested lists, task lists, and tables"></td>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/pertanyaan-agent.png" alt="The agent asks via a choice card before continuing"></td>
  </tr>
</table>

## Quick start (development)

Requirements: [Rust](https://rustup.rs) (version pinned in `rust-toolchain.toml`), [Bun](https://bun.sh), Windows 10/11.

```bat
dev.cmd                :: rebuild on save, restart Zandor Dev after pressing Enter
dev.cmd -Auto          :: restart automatically after every successful build
dev.cmd -NoMonitor     :: without the CPU/RAM monitor window
dev.cmd -Monitor       :: CPU/RAM monitor only
```

`dev.cmd` is a **single self-contained file** (batch + PowerShell) that incrementally builds `apps/desktop-gpui`, runs a
copy from `apps/desktop-gpui/target/run/`, and opens a CPU/RAM monitor window. Dev builds run as **Zandor Dev** (data in
`%APPDATA%\ZandorDev`), fully isolated from an installed Zandor.

Manual commands from `apps/desktop-gpui`:

```bash
cargo check --offline --tests       # fast iteration (no linking)
cargo test --offline <filter>       # tests for the module you touched
cargo test --offline                # full verification
```

For fast builds without rebuilding the dependency cache, configure the `rust-lld` linker + `incremental = true` in
`%USERPROFILE%\.cargo\config.toml` (details in [`AGENTS.md`](AGENTS.md)).

## Releasing

```bash
bun scripts/rilis.ts --keygen                 # once: create the update-signing key pair
bun scripts/rilis.ts 0.1.0 --notes "Notes"    # dist build, NSIS installer, sign, upload to GitHub Releases
bun scripts/rilis.ts 0.1.0 --dry-run          # same, without uploading (output in dist/rilis/)
```

Requires `cargo`, NSIS (`makensis`), and an authenticated GitHub CLI (`gh`).

## Repository layout

| Folder / file        | Contents                                                                                     |
| -------------------- | -------------------------------------------------------------------------------------------- |
| `apps/desktop-gpui/` | **Main app** (Rust GPUI): `src/core` logic, `src/shell` panels & pages, `src/ui` design system, `assets/`, `installer/` |
| `apps/desktop/`      | Old Tauri/React version (frozen, parity reference)                                           |
| `packages/`          | Old TypeScript packages: `core`, `ui`, `i18n`, `plugin` (the Zandor opencode plugin is still used) |
| `crates/`            | Rust crates for the Tauri workspace (`engine-supervisor`)                                    |
| `scripts/`           | Bun scripts: release, dev build marker, asset/i18n export to GPUI, license audit, etc.       |
| `spikes/`            | Phase 0 experiments (reference only, never import)                                           |
| `reference/`         | Third-party repo clones for reference (not committed)                                        |
| `docs/`              | Internal docs (PRD, architecture decisions, session context) — **kept locally, not in the repo**               |
| `dev.cmd`            | Single development script                                                                    |
| `engine.json`        | opencode engine version + sha256 pin                                                         |
| `AGENTS.md`          | Rules for AI agents working on this repo                                                     |

## Contributing with AI agents

Read [`AGENTS.md`](AGENTS.md) first. In short: work only in Zandor Dev, never touch an installed Zandor, follow the
tiered verification flow, and **commit every time an agent session finishes**.

## License

All rights reserved (`UNLICENSED`). Third-party dependencies must be permissively licensed (checked by
`bun run licenses` and `cargo deny`).
