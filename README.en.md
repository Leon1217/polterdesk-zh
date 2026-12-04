# Polterdesk — Multilingual Edition

[简体中文](README.md) · English

A Windows tray utility to show or hide desktop icons and optionally the taskbar by double-clicking an empty desktop area or pressing a global hotkey.

Based on [EternityX/polterdesk](https://github.com/EternityX/polterdesk), with the original MIT license and Git history preserved. This distribution is maintained by [Leon1217](https://github.com/Leon1217).

## Download

Get `polterdesk-1.3.0-windows-x64.zip` or `polterdesk.exe` from [Releases](https://github.com/Leon1217/polterdesk-zh/releases). Extract the ZIP and launch `polterdesk.exe`. No installer is needed. `SHA256SUMS.txt` contains the SHA-256 checksums.

Requires Windows 10 (1903+) / Windows 11, x64, and the [Visual C++ Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe). Windows may display a SmartScreen prompt for this unsigned community build.

## Languages

English, 简体中文, 繁體中文, 日本語, 한국어, Deutsch and Français. The default follows the Windows user locale; unsupported locales fall back to English. Choose **Language** to override it. Changes apply immediately to the settings window, tray menu and status tooltip, and persist across restarts.

Chinese locales using Hant, Taiwan, Hong Kong or Macau select Traditional Chinese; Hans selects Simplified Chinese. Existing settings without a language field continue to work.

## Usage

- Double-click an empty desktop area to show/hide icons, or use `Ctrl+Alt+H`.
- Click the tray icon to open settings; right-click for quick actions.
- **Icons:** change or clear the icon hotkey. Press Escape while capturing to clear it.
- **Taskbar:** enable combined icon/taskbar toggling, or assign a separate taskbar hotkey.
- **Language:** choose the interface language. **System:** enable startup, start in the tray, and configure close/minimize behavior.
- Use **Exit Polterdesk** to quit and restore desktop/taskbar visibility.

Settings are saved in `%APPDATA%\Polterdesk\settings.json`, shared with the original application. Only one Polterdesk instance runs at a time.

## Build and test

Install Rust stable, the MSVC C++ build tools, and a Windows 10/11 SDK containing `fxc.exe`.

```powershell
. ./scripts/setup-fxc.ps1
cargo clippy --locked -- -D warnings
cargo test --locked --lib --test settings_test
cargo build --locked --release
./scripts/package.ps1
```

The executable is in `target/release/`; the portable ZIP and checksums are in `dist/`. Other integration tests operate on the Windows desktop; run them deliberately in a suitable desktop session.

GitHub Actions performs these checks and packages every push to `master`/`main`. Pushing a `v*` tag also publishes the package as a GitHub Release after validation succeeds.

## Translation contributions

Catalogs are embedded UTF-8 JSON files in `locales/`; no external language packs are required. English source strings are keys. Keep keys and `{icons}` / `{taskbar}` placeholders identical across catalogs. Tests check catalog parity, placeholders, locale detection, tray tooltip length, settings migration and language persistence.

## License and credits

[MIT](LICENSE). Original copyright © 2026 EternityX. See [NOTICE](NOTICE) for upstream and UI-library attribution. The about page retains upstream links and license information.
