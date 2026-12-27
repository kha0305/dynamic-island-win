<p align="center">
  <img src="assets/banner.svg" alt="Win Dynamic Island Banner" width="100%" />
</p>

<p align="center">
  <strong>English</strong> | <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <a href="https://github.com/kha0305/dynamic-island-win/releases/latest"><img src="https://img.shields.io/github/v/release/kha0305/dynamic-island-win?style=flat-square&color=38BDF8" alt="Latest Release" /></a>
  <img src="https://img.shields.io/badge/Windows%2011-x64-0078D4?style=flat-square" alt="Windows 11 x64" />
  <img src="https://img.shields.io/badge/Rust-Pure%20Native-DEA584?style=flat-square" alt="Pure Rust" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22C55E?style=flat-square" alt="MIT License" /></a>
  <a href="#code-signing-policy"><img src="https://img.shields.io/badge/Code%20Signing-SignPath%20Foundation-6366F1?style=flat-square" alt="SignPath Foundation" /></a>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#download--install">Download &amp; Install</a> ·
  <a href="#build-from-source">Build from Source</a> ·
  <a href="#code-signing-policy">Code Signing Policy</a> ·
  <a href="#privacy-policy">Privacy Policy</a> ·
  <a href="SECURITY.md">Security</a>
</p>

---

## Highlights

| Area | Details |
| :--- | :--- |
| **Platform** | Windows 11 x64 (`v0.4.1`) |
| **Stack** | Pure Rust + `windows` crate (`+crt-static`, no VC++ Redistributable required) |
| **Performance** | `0%` idle CPU, `DwmFlush` 144Hz animation pacing, iGPU-preferred (`DXGI_GPU_PREFERENCE_MINIMUM_POWER`) |
| **Distribution** | Standard Installer (`WinDynamicIsland-Setup.exe`) and Portable ZIP (`WinDynamicIsland-win64.zip`) |
| **License** | [MIT License](LICENSE) |

---

## Features

### Interface & Motion
- **Real-time Liquid Glass:** `HostBackdropBrush` (`CLSID_D2D1Saturation` + `CLSID_D2D1GaussianBlur`) synchronized atomically with `CompositionDrawingSurface`, smoked-glass anti-glare layer, and adaptive album-art / theme accent colors.
- **Tab-Safe Notch & 144Hz Springs:** Collapses to a slim `152 x 16` DIP top-edge notch without blocking browser tabs, automatically hides for fullscreen games/videos, and sleeps at `0%` CPU when idle.
- **Standalone 7-Tab Settings Window:** Opens at `1040 x 680` DIP (`Display`, `HUD & Audio`, `Notifications`, `File Shelf`, `Image Theme`, `Anti & System`, `Updates`) with custom `.jpg`/`.png` wallpaper themes, interactive crop/zoom (`25%..=250%`), blur (`0..=28px`), and dark overlay controls.

### Media, HUDs & Utilities
- **Multi-Session Media Control (GSMTC):** Switches between active players (`AutoFollow` / `Manual`), renders rounded cover art, interactive timeline scrubbing, audio output icon (`Speakers` / `Headphones` / `Bluetooth`), and animated audio bars.
- **System HUDs:** Live overlays for volume scroll, AC/DC battery state, Bluetooth battery percentage, headphones, and USB peripherals (deduplicated by `ContainerId`), plus quick playback device switching (`IPolicyConfig`).
- **Multi-Channel Notifications:** Combines `wpndatabase.db` WAL snapshots (`winsqlite3.dll`) with `SetWinEventHook` + `IUIAutomation`, preloads real app icons (`IShellItem`), supports per-app filters, and scans up to `160` installed apps.
- **Smart File Shelf (`336` DIP):** Bidirectional OLE Drag-Drop (`CF_HDROP`), left/right dock placement, background recursive folder file/size counter (skips symlinks/junctions), multi-select checkboxes, double-click open, and strictly read-only on disk (never deletes original files).
- **Agent Activity Tracking:** Monitors `agy CLI`, `Anti IDE`, and `Anti App` sessions across 10 states via `--anti-hook` and `transcript.jsonl`, with dual-pill layout and quick window focus.

---

## Download & Install

Get the latest release from [GitHub Releases](https://github.com/kha0305/dynamic-island-win/releases):

1. **Installer (Recommended):** Run `WinDynamicIsland-Setup.exe` to install into `%LOCALAPPDATA%\Programs\WinDynamicIsland`, create shortcuts, and register standard Windows uninstall support.
2. **Portable:** Extract `WinDynamicIsland-win64.zip` to a permanent folder and run `win-dynamic-island.exe`.
3. **Updates:** Right-click the tray icon and select **Kiểm tra cập nhật** (or open the **Updates** tab) for `SHA-256` verified HTTPS updates.

---

## Architecture

| Path | Responsibility |
| :--- | :--- |
| `src/main.rs` | Entry point, `--anti-hook`, `--uninstall`, single-instance mutex, `OleInitialize` |
| `src/window/` | Main overlay window, detached Settings window (`settings_win.rs`), `CombineRgn`, input & worker routing |
| `src/state/` | Mode state machine, spring physics (`animator.rs`), geometry, shared hitboxes |
| `src/renderer/` | Direct2D / DirectWrite / WinRT `CompositionDrawingSurface` layers and views |
| `src/hud/` | WASAPI volume monitor, power/battery tracker, Bluetooth/USB PnP watcher, `IPolicyConfig` |
| `src/media.rs` | Async GSMTC media worker, WIC artwork decoding, timeline seeking |
| `src/notifications.rs` | Multi-channel notification watcher (`wpndatabase.db` + UIA) and app scanner |
| `src/shelf.rs` | File Shelf state, background `ShelfCountWorker`, OLE `CF_HDROP` drag-and-drop |
| `src/anti.rs` | Agent hook integration, `transcript.jsonl` tail reader, directory watcher |
| `src/theme_image.rs` | `1024px` theme wallpaper pipeline, linear blur, embedded PE icon loader |
| `src/install.rs`, `src/bin/setup.rs` | Installer, COM shortcuts, uninstaller |
| `src/updater.rs`, `src/json_mini.rs` | `WinHTTP` updater, zero-dependency JSON parser, pure-Rust `SHA-256` |
| `src/vsync.rs`, `src/watcher.rs`, `src/tray.rs`, `src/config.rs` | `DwmFlush` pacer, fullscreen/monitor watcher, tray menu, `config.ini` |

---

## Build from Source

Requires Rust MSVC (`x86_64-pc-windows-msvc`):

```powershell
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked --bin win-dynamic-island
$env:WDI_SETUP_PAYLOAD = (Resolve-Path target\release\win-dynamic-island.exe).Path
cargo build --release --locked --bin win-dynamic-island-setup
```

Release binaries are written to `target\release\win-dynamic-island.exe` and `target\release\win-dynamic-island-setup.exe`.

---

## Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Scope:** Only official Windows release binaries built directly from source via GitHub Actions (`.github/workflows/release.yml`) are signed: `win-dynamic-island.exe` and `WinDynamicIsland-Setup.exe`. Local developer builds and unmerged pull requests are never signed.
- **Team Roles:**
  - **Committers & Reviewers:** `@kha0305` (maintains source code and reviews changes merged to `main`).
  - **Approvers:** `@kha0305` (manually approves release signing requests on SignPath with MFA enabled).
- **Verification:**
  ```powershell
  Get-AuthenticodeSignature .\WinDynamicIsland-Setup.exe | Format-List Status, SignerCertificate
  ```
  Report any signature mismatch or suspicious binary via [SECURITY.md](SECURITY.md) or [GitHub Issues](https://github.com/kha0305/dynamic-island-win/issues).

---

## Privacy Policy

Win Dynamic Island runs entirely locally on Windows, collects zero telemetry, and does not send private user data to external servers. The only network request is an optional user-initiated HTTPS check to GitHub Releases (`WinHTTP`) to fetch updates verified by `SHA-256` checksums.

---

## License

Released under the [MIT License](LICENSE).
