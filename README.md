# Rustify

**A Windows launcher for Spotify Desktop, Spicetify and Marketplace**  
Version 0.3.0 · Windows 10 and 11 x64 · MIT license

Rustify sets up missing components, checks whether Spotify’s interface needs repair, then starts Spotify and exits. You get the regular Spotify desktop player with Spicetify themes and extensions. Rustify runs no background watcher.

**New here?** Start with [Quick start](#quick-start). If Spotify updated and Marketplace disappeared, see [Repair and recovery](#repair-and-recovery). For measurements and known limitations, see the [v1.0.0 release notes](Rustify_Release_Notes.md).

## Quick start

1. Run **`Rustify.exe`** as a regular Windows user. You only need the executable to start setup. The blue icon is embedded.
2. Review the list of missing components. If Spotify is missing, finish the official installer and sign in inside Spotify.
3. When prompted, right-click Spotify in the Windows system tray and choose **Quit**. Return to Rustify and click **OK**.
4. After Spotify opens, select **Marketplace** to browse themes, extensions and snippets. Existing theme and plugin choices are preserved during normal repairs.

Use Rustify again after a Spotify update. It checks for a version change or missing interface files when you launch it. Spotify updates remain enabled.

### What you need

- The regular Windows desktop installation at `%APPDATA%\Spotify`. Rustify can install it. The Microsoft Store package and custom installation paths are unsupported.
- Internet access for missing downloads and the Windows tools `curl.exe`, `tar.exe` and Windows PowerShell.
- A Spotify account for listening. Spotify handles sign-in. Rustify does not ask for your password.

## Choose a launch mode

**Quit Spotify completely before switching modes.** Closing the window can leave Spotify running in the tray, and an existing process keeps its original settings.

| Goal | PowerShell command |
| --- | --- |
| Launch with lower-memory settings | `.\Rustify.exe` |
| Keep Spicetify and use Spotify’s usual memory settings | `.\Rustify.exe --standard` |
| Check Marketplace files and the navigation route without starting Spotify | `.\Rustify.exe --check` |
| Reapply Spicetify and launch with lower-memory settings | `.\Rustify.exe --repair` |
| Restore the original Spotify interface while keeping Spicetify preferences | `.\Rustify.exe --restore` |

Run these commands from the folder containing `Rustify.exe`. To repair without opening Spotify afterward, use `.\Rustify.exe --repair --no-launch`. The `--no-launch` modifier must follow a mode.

If your copy includes the **Original Spotify** folder, its shortcuts correspond to `--standard`, `--repair` and `--restore`. Windows shortcuts can point to a specific installation path. Use the commands above if you move the folder or switch PCs.

### How much memory does it save?

In one playback comparison, Spotify’s processes averaged **972 MiB** in standard mode and **642 MiB** with the memory settings enabled. A separate run with animated Frosty effects averaged **734 MiB**. These are measurements from one PC. Themes, plugins, playback, browsing and Spotify updates can change the result.

Default launches and repairs pass `--js-flags=--optimize-for-size` and `--enable-low-end-device-mode` to Spotify. These switches favor lower memory use without imposing a RAM limit. Try `--standard` if scrolling, artwork or playback becomes less responsive. Rustify does not guarantee lower CPU use.

## Repair and recovery

| Symptom | What to do |
| --- | --- |
| Marketplace disappeared after an update | Launch Rustify. If Marketplace is still missing, quit Spotify and run `--repair`. |
| The check passes but a plugin fails | The check verifies files and routing. Disable the affected extension in Marketplace and check its compatibility. |
| Rustify reports a version mismatch | Open Spotify normally once, let it finish updating, then quit it and retry. Check the [Spicetify releases](https://github.com/spicetify/cli/releases) if the error persists. |
| You want to keep the original interface | Run `--restore`, then open Spotify directly on future launches. Rustify’s normal launch reapplies Spicetify. |

Rustify stages changes in `%APPDATA%\spicetify\Rustify-work`. It checks the patched interface and matching backup before replacing the active files. If replacement fails, it attempts to undo completed moves. If Rustify reports an interrupted rollback, keep the recovery folder.

- **Original interface packages** are stored in `%APPDATA%\spicetify\Backup`.
- **Latest patch output** is written to `%APPDATA%\spicetify\Rustify-last.log` when the patch command returns. Review logs for personal paths before sharing them.

## Downloads and compatibility

Rustify verifies the Spotify installer’s Windows signature and checks that its publisher is Spotify AB. It checks downloaded archives against pinned SHA-256 hashes for [Spicetify CLI 2.46.7](https://github.com/spicetify/cli/releases/tag/v2.46.7) and [Marketplace 1.0.12](https://github.com/spicetify/marketplace/releases/tag/v1.0.12). These pins apply to missing components. Existing installations are reused.

The launcher does not bundle Spotify, personal settings or third-party Marketplace plugins. It does not add itself to Windows startup or change the system PATH. Install extensions only from sources you trust.

## Build from source

Extract `Rustify-source.zip` and open PowerShell in the directory containing `Cargo.toml`. Use stable Rust for Windows x64. There are no third-party Cargo dependencies.

The icon build step needs `rc.exe` from the Windows SDK or `llvm-rc.exe` for MSVC. For GNU builds, put `windres.exe` on PATH or set `WINDRES` to its full path. Keep `rustify.ico`, `rustify.rc` and `build.rs` in the project.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\rustify.exe --check
```

The last command checks an existing Spotify installation. To test the release downloads in a temporary directory without running the Spotify installer, use `cargo test --locked -- --include-ignored`.

## License

Rustify’s launcher code is MIT licensed. See `LICENSE` in the source package. Spotify, Spicetify and Marketplace have their own terms and licenses. Rustify is an independent project with no official affiliation or endorsement.

