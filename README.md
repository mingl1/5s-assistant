# 5s Assistant — Multi-OP.GG MVP

A lightweight native **Tauri v2** (Rust + React/TypeScript/Tailwind) desktop companion for League of Legends 5v5s that automatically detects your opponents and opens their **Multi-OP.GG** once per lobby/draft/match.

## Features (Phase 1 MVP)

- **Mode-Aware Automatic Enemy Detection**
  - **Ranked 5s (`queueId: 710`) Champ Select:** Reads visible `theirTeam` entries from LCU `/lol-champ-select/v1/session` and resolves each `puuid`/`summonerId` to `GameName#TagLine` as soon as Champ Select starts.
  - **Custom 5v5 / Scrims / Tournament Draft:** Reads LCU `/lol-lobby/v2/lobby` (`customTeam100` / `customTeam200`) pre-draft relative to your team.
  - **Clash (`queueId: 700`):** Reads the opposing bracket roster via `/lol-clash/v1/*` during scouting pre-draft.
  - **Ranked Flex / Normal Draft Loading Screen & In-Game:** Automatically pulls enemies via LCU `/lol-gameflow/v1/session` and Riot's official **Live Client Data API** (`https://127.0.0.1:2999/liveclientdata/playerlist`) once the match loads.
- **Riot Policy & Streamer Mode Compliant:** Strictly skips any player with `nameVisibilityType === "HIDDEN"` or masked Live Client names (Patch 25.20+ Streamer Mode). No de-anonymization hacks, memory reading, DLL injection, or input automation.
- **Session Deduplication:** Auto-opens Multi-OP.GG **once per lobby / champ select / match** (waits for 5 enemies in Custom lobbies so tabs aren't spammed while players join).
- **Auto Region Detection:** Reads platform from LCU `/riotclient/region-locale` and maps across all 17 OP.GG regions (`na`, `euw`, `eune`, `kr`, `jp`, `br`, `lan`, `las`, `oce`, `tr`, `ru`, `ph`, `sg`, `th`, `tw`, `vn`, `me`), with manual override.
- **Instant Paste IGNs Fallback:** Paste Ranked 5s click-to-copy enemy names, `"Name #TAG joined the lobby"` lines, or comma/newline lists to parse & launch Multi-OP.GG immediately.
- **Built-in Offline Simulator:** Test Ranked 5s Champ Select, Custom 5v5, Clash Scouting, Flex In-Game (`:2999`), Streamer Mode, and hidden Flex Champ Select without needing League open.

---

## Prerequisites

- **Node.js** 20+ and **npm** 10+
- **Rust** toolchain (latest stable via `rustup`, 1.92+)
- **OS-specific Tauri v2 prerequisites:**
  - **Windows 10/11:** Microsoft Visual Studio C++ Build Tools + WebView2 (pre-installed on Windows 10/11)
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`)

---

## Development

```bash
# 1. Install frontend dependencies
npm install

# 2. Launch the native Tauri v2 desktop app in dev mode
npm run tauri dev
```

To run just the frontend UI in a browser (with the built-in offline simulator active):

```bash
npm run dev
```

---

## Building a Production Installer

```bash
npm run tauri build
```

Built installers are output under `src-tauri/target/release/bundle/`:
- **Windows:** `.msi` and NSIS `.exe`
- **macOS:** `.app` and `.dmg`

---

## CI/CD & Downloading Pre-Built Executables

GitHub Actions automatically builds and packages desktop installers for Windows and macOS:

- **PR & `main` Builds (`.github/workflows/ci.yml`):** Every pull request and push to `main` runs frontend/Rust checks and uploads downloadable Windows (`.exe`, `.msi`) and macOS (`.dmg`) build artifacts under the **Actions** tab.
- **GitHub Releases (`.github/workflows/release.yml`):** Pushing a version tag (`v*`) builds Windows and macOS installers and publishes them directly to the repository's **Releases** page:

```bash
git tag v0.1.0
git push origin v0.1.0
```

---

## Running Tests & Checks

```bash
# TypeScript typecheck & frontend unit tests
npm run typecheck
npm test
npm run build

# Rust tests, typecheck & clippy
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
```
