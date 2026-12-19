# 5s Assistant — Multi-OP.GG

A lightweight native **Tauri v2** (Rust + React/TypeScript/Tailwind) desktop companion for League of Legends 5v5s that automatically detects your opponents and opens their **Multi-OP.GG** once when Champ Select starts.

## Features

- **Mode-Aware Automatic Enemy Detection**
  - **Ranked 5s (`queueId: 710`) Champ Select:** Reads visible `theirTeam` entries from LCU `/lol-champ-select/v1/session` and resolves each `puuid`/`summonerId` to `GameName#TagLine` as soon as Champ Select starts.
  - **Custom 5v5 / Scrims / Tournament Draft:** Reads LCU `/lol-lobby/v2/lobby` (`customTeam100` / `customTeam200`) pre-draft relative to your team, then Champ Select. Auto-open waits until Custom Champ Select (5 visible enemies).
  - **Clash (`queueId: 700`):** Reads the opposing bracket roster via `/lol-clash/v1/*` during scouting pre-draft. Auto-open waits until Clash Champ Select.
  - **Ranked Flex / Normal Draft Loading Screen & In-Game:** Pulls enemies via LCU `/lol-gameflow/v1/session` and Riot's official **Live Client Data API** (`https://127.0.0.1:2999/liveclientdata/playerlist`) once the match loads. These queues hide names in Champ Select, so Multi-OP.GG is opened manually after names appear.
- **Riot Policy & Streamer Mode Compliant:** Strictly skips any player with `nameVisibilityType === "HIDDEN"` or masked Live Client names (Patch 25.20+ Streamer Mode). No de-anonymization hacks, memory reading, DLL injection, or input automation.
- **Session Deduplication:** Auto-opens Multi-OP.GG **once per match, only during Champ Select** (waits for 5 visible enemies in Custom Champ Select). Loading screen and in-game never auto-open.
- **Auto Region Detection:** Reads platform from LCU `/riotclient/region-locale` and maps across all 17 OP.GG regions (`na`, `euw`, `eune`, `kr`, `jp`, `br`, `lan`, `las`, `oce`, `tr`, `ru`, `ph`, `sg`, `th`, `tw`, `vn`, `me`), with manual override.
- **Instant Paste IGNs Fallback:** Paste Ranked 5s click-to-copy enemy names, `"Name #TAG joined the lobby"` lines, or comma/newline lists to parse & launch Multi-OP.GG immediately.

---

## Prerequisites

- **Node.js** 20+ and **npm** 10+
- **Rust** toolchain (latest stable via `rustup`, 1.92+)
- **Windows 10/11:** Microsoft Visual Studio C++ Build Tools + WebView2 (pre-installed on Windows 10/11)

---

## Development

```bash
# 1. Install frontend dependencies
npm install

# 2. Launch the native Tauri v2 desktop app in dev mode
npm run tauri dev
```

To run just the frontend UI in a browser (LCU and Live Client detection require running the native Tauri app):

```bash
npm run dev
```

---

## Building a Production Installer

```bash
npm run tauri build
```

Built Windows installers are output under `src-tauri/target/release/bundle/`:
- **NSIS installer:** `.exe`
- **MSI installer:** `.msi`

---

## CI/CD & Downloading Pre-Built Executables

GitHub Actions automatically builds and packages desktop installers for Windows:

- **PR & `main` Builds (`.github/workflows/ci.yml`):** Every pull request and push to `main` runs frontend/Rust checks and uploads downloadable Windows (`.exe`, `.msi`) build artifacts under the **Actions** tab.
- **GitHub Releases (`.github/workflows/release.yml`):** Pushing a version tag (`v*`) builds Windows installers and publishes them directly to the repository's **Releases** page:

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
