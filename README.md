# Rustify

Rustify is an unofficial Windows launcher for the regular Spotify desktop app with Spicetify and Marketplace. It checks the installation, repairs the interface after updates when needed, launches Spotify and exits. No background watcher or separate web player runs.

## Run

1. On Windows 10 or 11 x64, double-click `Rustify.exe` as a regular user.
2. On a new PC, review the first-run prompt. Rustify downloads missing components from the official projects. Finish Spotify installation and sign in **inside Spotify**. Quit Spotify from the tray, then return to Rustify.
3. Use the Marketplace button in Spotify to choose extensions and themes. Launch with Rustify after an update.

Rustify uses the regular per-user desktop installation under `%APPDATA%\Spotify`. It does not modify the Microsoft Store package. An existing Spicetify configuration pointing elsewhere is left untouched. On another PC this installs the real Spotify app. It is not a portable copy of Spotify.

## How it works

- The executable contains the Rust setup and repair code. Spotify, the Spicetify CLI, Marketplace and user data are not redistributed.
- Setup uses Windows curl, tar and Windows PowerShell for downloads, extraction and signature or checksum checks. Rustify verifies the Spotify AB signing identity and pins the SHA-256 digests of the [Spicetify 2.46.7](https://github.com/spicetify/cli/releases/tag/v2.46.7) and [Marketplace 1.0.12](https://github.com/spicetify/marketplace/releases/tag/v1.0.12) Windows setup assets. It never runs a downloaded PowerShell script.
- A repair stages a copy of the desktop interface, a one-line version preference, and the configured theme and extensions. It checks the backup, wrapper, extension, route and version before replacing the interface. It retains stock packages under `%APPDATA%\spicetify\Backup`.
- Normal launches and repairs pass `--js-flags=--optimize-for-size` and `--enable-low-end-device-mode` to Spotify. These ask its JavaScript engine and Chromium to favor memory savings. They affect new processes only. Quit Spotify from its tray menu before changing modes. If scrolling, artwork quality or responsiveness suffer, try `--standard`. Your Spotify version can ignore or change the behavior of these switches.
- The CLI uses a separate 100 MiB soft Go memory target during patching. Neither the patcher nor the playback mode imposes a hard RAM limit.
- Spotify updates stay enabled. New Spotify builds can break Spicetify. The pinned CLI lists support through Spotify 1.3.9 on Windows. Marketplace file checks and restore also passed on the tested 1.3.13.2972 build. That does not guarantee all plugins will work.
- Existing installations and theme choices take priority. Rustify does not add itself to Startup, modify PATH, collect credentials or install extra Marketplace extensions.

## Maintenance

Run these from the folder containing the executable in PowerShell.

| Command | Action |
| --- | --- |
| `.\Rustify.exe` | Set up missing components and launch Spotify in lower-memory mode |
| `.\Rustify.exe --standard` | Keep Spicetify and launch without the two memory switches |
| `.\Rustify.exe --check` | Check installed Marketplace files and route without writes or launching |
| `.\Rustify.exe --repair` | Force a new staged patch using matching original files |
| `.\Rustify.exe --restore` | Restore stock interface files and preserve Spicetify preferences |

To stay on stock Spotify after restore, open Spotify normally. Running Rustify again reapplies Spicetify. A failed patch writes diagnostics to `%APPDATA%\spicetify\Rustify-last.log` when the CLI ran. Check [Spicetify compatibility](https://github.com/spicetify/cli/releases) before updating the pinned versions. Install extensions only from sources you trust.

## Build from source

Use a stable Rust toolchain for Windows x64. The launcher has no third-party Cargo dependencies.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\rustify.exe --check
```

For an optional network test, run `cargo test --locked -- --include-ignored`. The download test verifies official assets in a temporary folder. It does not run the Spotify installer.

## License

The launcher source is MIT licensed. Spotify and Spicetify are independent projects with their own terms and licenses. Rustify is not affiliated with or endorsed by either project.

