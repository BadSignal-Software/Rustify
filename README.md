# Rustify

[![Version](https://img.shields.io/badge/Version-1.0.1-blue)](#)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011%20x64-0078D6)](#)
[![License](https://img.shields.io/badge/License-MIT-green)](#)

**A lightweight Windows launcher for Spotify Desktop, Spicetify, and Marketplace.**

**WARNING Rustify Is A WIP If You Experince Any Bugs Please Open A Issue In The Issues Tab**

----------------------------------------------------------------------------------------------------------------------------------------------

Spotify With Rustify When Minimised/Open In Background

<img width="910" height="99" alt="New rustifu" src="https://github.com/user-attachments/assets/c283e8e6-142a-4ca3-b5c3-6910949fb1c4" />

----------------------------------------------------------------------------------------------------------------------------------------------

Spotify With Rustify When Open On Screen

<img width="913" height="87" alt="rustify when opem" src="https://github.com/user-attachments/assets/67613e7c-b986-4104-a339-a5ba43b1fa9a" />

----------------------------------------------------------------------------------------------------------------------------------------------

Rustify sets up missing components, verifies and repairs Spotify’s interface after updates, starts Spotify, and exits immediately—leaving **no background watcher** running. You get the standard Spotify desktop player enhanced with Spicetify themes and extensions.

**Languages Used In Rustify**

**Rust** - Main executable, launcher, installer and repair system

**JavaScript** - Theme animations and HD album artwork fixes

**CSS	Spotify** - interface styling and visual effects

**PowerShell** - Download verification, testing and Windows integration

**Additional technologies**

**TOML** - Rust project configuration.

**YAML** - GitHub Actions build automation.

**Markdown** - README and release notes.

**Rustify itself is written in Rust. Spicetify's existing CLI is written in Go, and Spotify retains its original engine.**

---

## 🚀 Quick Start

1. **Run `Rustify.exe`** as a regular Windows user (the blue icon is embedded—no extra files are needed to start setup).
2. **Install & Sign In:** Review the list of missing components. If Spotify is missing, finish the official installer and sign in **inside Spotify**.
3. **Quit to Tray:** When prompted, right-click Spotify in the Windows system tray and select **Quit**. Return to Rustify and click **OK**.
4. **Customize:** Once Spotify opens, click **Marketplace** to browse themes, extensions, and snippets.

> **Automatic Update Handling:** Spotify updates remain enabled. Simply launch Spotify through `Rustify.exe` after an update—it checks for version changes or missing interface files and repairs them automatically while preserving your themes and plugins.

### Requirements

- **Installation:** The regular Windows desktop installation at `%APPDATA%\Spotify` (Rustify can install this for you). *Microsoft Store packages and custom installation paths are unsupported.*
- **Environment:** Internet access for missing downloads, plus built-in Windows tools (`curl.exe`, `tar.exe`, and Windows PowerShell).
- **Account:** A Spotify account. Spotify handles authentication directly—Rustify never asks for your password.

---

## ⚙️ Launch Modes & CLI Commands

> ⚠️ **Important:** **Quit Spotify completely from the system tray before switching modes.** Closing the window leaves Spotify running in the background, and existing processes retain their original flags.

Run these commands in PowerShell from the folder containing `Rustify.exe`:

**Commands Are Optional**
| Command | Mode / Action |
| :--- | :--- |
| `.\Rustify.exe` | **Default:** Launch Spotify with lower-memory settings. |
| `.\Rustify.exe --standard` | **Standard:** Keep Spicetify active using Spotify’s usual memory settings. |
| `.\Rustify.exe --check` | **Verify:** Check Marketplace files and navigation routes without starting Spotify. |
| `.\Rustify.exe --repair` | **Repair:** Reapply Spicetify and launch with lower-memory settings. |
| `.\Rustify.exe --restore` | **Restore:** Revert to the original Spotify interface while keeping Spicetify preferences. |

- **Headless Flag:** Append `--no-launch` after a mode (e.g., `.\Rustify.exe --repair --no-launch`) to perform maintenance without opening Spotify afterward.
- **Included Shortcuts:** If your download includes the **Original Spotify** folder, its shortcuts map directly to `--standard`, `--repair`, and `--restore`. *(Note: Windows `.lnk` shortcuts point to fixed paths—use the PowerShell commands above if you move the folder or switch PCs.)*

---

## 🧠 Memory Optimization

Default launches and repairs pass `--js-flags=--optimize-for-size` and `--enable-low-end-device-mode` to Spotify. These flags encourage lower memory consumption without enforcing a hard RAM cap or guaranteeing lower CPU usage.

- **Measured Benchmarks (Single-PC Tests):**
  - **Standard Playback:** Averaged **642 MiB** with memory settings enabled vs. **972 MiB** in standard mode.
  - **With Animated Effects:** Averaged **600 MiB – 800 MiB**.
- **Trade-offs:** Actual usage varies based on themes, plugins, browsing, and Spotify updates. Switch to `--standard` if scrolling, artwork loading, or playback feels less responsive.

---

## 🛠️ Troubleshooting & Recovery

| Symptom | Solution |
| :--- | :--- |
| **Marketplace disappeared after an update** | Launch Rustify normally. If Marketplace is still missing, quit Spotify completely and run `.\Rustify.exe --repair`. |
| **Check passes, but a plugin fails** | `--check` verifies core files and routing. Disable the broken extension in Marketplace and check its compatibility. |
| **Version mismatch error** | Open Spotify normally once, let it finish updating, quit it from the tray, and retry. Check [Spicetify releases](https://github.com/spicetify/cli/releases) if the issue persists. |
| **Want to keep stock Spotify** | Run `.\Rustify.exe --restore`, then open Spotify directly in the future (running Rustify normally reapplies Spicetify). |

### Backup & Rollback Safety

Rustify stages changes in `%APPDATA%\spicetify\Rustify-work` and validates both the patched interface and matching backup before replacing active files. If a file move fails, Rustify automatically attempts to roll back completed changes *(if an interrupted rollback is reported, keep the recovery folder)*.

- **Stock Backups:** `%APPDATA%\spicetify\Backup`
- **Patch Logs:** `%APPDATA%\spicetify\Rustify-last.log` *(review for personal file paths before sharing)*

---

## 🔒 Security & Compatibility

- **Signature & Hash Verification:** Rustify verifies that the Spotify installer carries a valid Windows Authenticode signature from **Spotify AB**, and validates missing downloads against pinned SHA-256 hashes for [Spicetify CLI 2.46.7](https://github.com/spicetify/cli/releases/tag/v2.46.7) and [Marketplace 1.0.12](https://github.com/spicetify/marketplace/releases/tag/v1.0.12). Existing installations are reused.
- **Zero Bloat:** Does not bundle Spotify, personal data, or third-party plugins. Does not modify your system `PATH` or add itself to Windows startup. *Only install extensions from sources you trust.*

---

## 🔨 Build from Source

Extract `Rustify-source.zip` and open PowerShell in the directory containing `Cargo.toml`. Built with stable Rust for Windows x64 with **zero third-party Cargo dependencies**.

- **Icon Build Tools:** Requires `rc.exe` (Windows SDK) or `llvm-rc.exe` for MSVC builds. For GNU builds, ensure `windres.exe` is on `PATH` or set `WINDRES` to its full path. Keep `rustify.ico`, `rustify.rc`, and `build.rs` in the project root.

```powershell
# Run unit tests
cargo test --locked

# Build release binary
cargo build --release --locked

# Verify an existing Spotify installation
.\target\release\rustify.exe --check
```

To test release downloads and hash verification in a temporary directory without running the Spotify installer:

```powershell
cargo test --locked -- --include-ignored
```

---

## 📄Disclaimer

**Rustify is an independent, third-party launcher built to work alongside Spotify and Spicetify. While it utilizes the open-source Spicetify CLI and Marketplace tools to customize the Spotify desktop client, Rustify is not affiliated with, endorsed by, or officially connected to Spotify AB or the Spicetify team.**
