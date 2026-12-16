# Rustify

**Rustify** is a fast, lightweight, zero-dependency Windows launcher and installer for **Spotify Desktop** with **Spicetify** and **Marketplace**. Written in Rust, it automates setup, verifies asset integrity, repairs the UI after Spotify updates, and launches Spotify in a memory-optimized mode—then exits immediately without leaving any background watchers running.

---

## ⚡ Key Highlights

- **Lower Memory Footprint:** Launches Spotify with V8 and Chromium memory-saving flags (`--js-flags=--optimize-for-size` and `--enable-low-end-device-mode`), typically bringing RAM usage down to **~600–750 MB** compared to standard Spicetify setups that often sit around **1.1–1.3 GB**. *(Note: Actual RAM usage varies depending on installed themes, extensions, and Spotify version.)*
- - **Lower Cpu Footprint:** Used to use around 20% odd of CPU, We optimised it to use 0.2% - 0.8%, again actual CPU Usage depends on installed elements.
- **Zero Background Overhead:** Checks and patches your installation on launch, starts Spotify, and exits cleanly.
- **One-Click First-Time Setup:** Automatically fetches and verifies the official Spotify Desktop installer, Spicetify CLI (`v2.46.7`), and Spicetify Marketplace (`v1.0.12`).
- **Safe, Atomic Patching:** Stages patches in an isolated temporary workspace with automatic rollback on failure, keeping your stock Spotify files backed up under `%APPDATA%\spicetify\Backup`.
- **Verified Downloads:** Validates the Spotify AB Authenticode signature and checks pinned SHA-256 hashes for Spicetify and Marketplace releases—never executing unverified scripts.

---

## 🚀 Quick Start

1. Download the latest release archive (`Full Rustify.zip`) and extract it to a folder of your choice.
2. On **Windows 10 or 11 (x64)**, double-click **`Rustify-1.0.0.exe`** as a regular user.
3. **First-Time Setup (New PC):**
   - Review and accept the setup prompt. Rustify will download any missing components from official sources.
   - Complete the Spotify installation, sign in **inside Spotify**, and quit Spotify completely from the system tray icon so Rustify can finish applying Spicetify and Marketplace.
4. Use the **Marketplace** tab inside Spotify to browse and install themes and extensions.
5. Whenever Spotify updates, simply launch Spotify via `Rustify.exe` again to automatically repair the interface.

> **Included Shortcuts:** The release bundle includes convenient Windows shortcuts for **`Standard Spotify with Spicetify`**, **`Repair Spicetify`**, and **`Restore original Spotify`**.

---

## 🛠️ CLI Flags & Maintenance

You can run `Rustify.exe` from PowerShell or Command Prompt with the following arguments:

| Command | Description |
| :--- | :--- |
| `.\Rustify.exe` | Set up missing components, repair if needed, and launch Spotify in lower-memory mode (`~600–750 MB` RAM). |
| `.\Rustify.exe --standard` | Keep Spicetify active, but launch Spotify **without** the low-memory Chromium/V8 flags (useful if scrolling or high-res artwork feels throttled). |
| `.\Rustify.exe --check` | Verify that Marketplace files and navigation routes are intact without modifying files or launching Spotify. |
| `.\Rustify.exe --repair` | Force a clean, isolated re-patch using your matching stock Spotify backup. |
| `.\Rustify.exe --restore` | Revert Spotify back to its original stock interface while preserving your Spicetify themes and preferences. |
| `.\Rustify.exe --no-launch` | Perform setup or repair checks without launching Spotify afterward. |

> **Tip:** Because Chromium launch flags only apply to new processes, completely quit Spotify from the system tray before switching between default mode and `--standard`.

---

## 🔍 How It Works & Compatibility

- **Standard Desktop Path:** Targets the regular per-user installation at `%APPDATA%\Spotify`. It does not touch Microsoft Store builds, and if you already have a custom Spicetify setup pointing elsewhere, Rustify leaves it untouched.
- **Patcher Resource Caps:** During patching, Rustify constrains the Spicetify Go CLI with `GOMEMLIMIT=100MiB` and `GOMAXPROCS=2` so patching stays lightweight.
- **Compatibility:** Pinned to Spicetify CLI `2.46.7` and Marketplace `1.0.12` (tested up to Spotify `1.3.13.2972`). If a patch fails, diagnostic output is saved to `%APPDATA%\spicetify\Rustify-last.log`.
- **Privacy & Cleanliness:** Rustify does not add itself to Windows Startup, modify your system `PATH`, collect credentials, or bundle third-party extensions.

---

## 🔨 Building from Source

Rustify has **zero third-party Cargo dependencies** and builds cleanly with a stable Windows x64 Rust toolchain:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\rustify.exe --check
```

To run the optional network verification test (which downloads and checks release hashes in a temporary directory without installing Spotify):

```powershell
cargo test --locked -- --include-ignored
```

---

## 🪲 Bugs

If you see any bugs please open an issue on this REPO, we will try to respnd as fast as possible. Also it is important to note not all extensions or themes have been tested, so we dont know their behaviour.

## 📄 License

Rustify is licensed under the **MIT License**. Spotify and Spicetify are independent projects subject to their own respective licenses and terms of service; Rustify is not affiliated with or endorsed by either project.
