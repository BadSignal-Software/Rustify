# Rustify

[![Version](https://img.shields.io/badge/Version-2.0.0-blue)](https://github.com/BadSignal-Software/Rustify/releases/tag/2.0.0)
![Windows x64](https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D6)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

**Work in progress.** Please [report bugs](https://github.com/BadSignal-Software/Rustify/issues) with steps to reproduce.

**A Windows x64 launcher and repair tool for Spotify Desktop and Spicetify.**
[Release notes](CHANGELOG.md) · [MIT license](LICENSE) · [Build from source](#build-from-source)

Rustify checks the current Windows user's Spotify setup, prepares missing components with permission, starts Spotify and exits. Spotify handles sign-in, music, Home and playlists. Spicetify handles themes and extensions. Rustify has no background service.

## Getting started

1. Download [Rustify.exe](https://github.com/BadSignal-Software/Rustify/releases/download/2.0.0/Rustify.exe) from the 2.0.0 release or build it from source. The icon is embedded. Run it as your regular Windows user.
2. Review the setup prompt. On a new profile Rustify offers Spotify Desktop, Spicetify CLI and Marketplace as needed. Existing Spicetify profiles keep their current Marketplace preference.
3. If asked, finish signing in inside Spotify, then select **Quit** from Spotify's system tray menu. Closing the window may leave Spotify running.
4. Run Rustify again if setup was interrupted. Once Spotify opens, use Marketplace if enabled, or manage themes and extensions with your existing Spicetify tools.

**Coming from an earlier release?** Replace the launcher with the new EXE. A healthy installation launches without a rebuild. To apply the new player widget compatibility fix to an existing installation, quit Spotify and run `.\Rustify.exe --repair` once.

## Compatibility

| Component | Supported setup |
| --- | --- |
| Windows | Targeted at Windows 10/11 x64 with Windows PowerShell, .NET Framework and system curl available |
| Spotify | Regular per-user desktop installation under `%APPDATA%\Spotify` with its standard prefs file |
| Spicetify | CLI at `%LOCALAPPDATA%\spicetify\spicetify.exe`. Settings in `%APPDATA%\spicetify` or an absolute `SPICETIFY_CONFIG` directory on the same drive |
| Themes and extensions | Existing Spicetify selections, local files, custom apps and Marketplace installs. Third-party compatibility depends on the Spotify and Spicetify versions |
| Installation | Internet for missing packages and enough free space to stage a copy of the interface, backup and customisations |

Microsoft Store paths, portable Spotify installs, linked theme or extension directories, alternate Spotify prefs paths, macOS and Linux are outside this release's scope. Rustify does not migrate Store profiles. Only use one Rustify setup or repair at a time.

## Commands

Open PowerShell in the folder containing the EXE. Choose one mode per invocation.

| Command | Behaviour |
| --- | --- |
| `.\Rustify.exe` | Set up missing components, repair when needed and launch with memory-saving hints |
| `.\Rustify.exe --standard` | Same setup and checks, without Rustify's extra launch flags |
| `.\Rustify.exe --check` | Read-only version and interface check. Checks Marketplace routes when configured. Exit code 0 means the interface check passed |
| `.\Rustify.exe --repair` | Rebuild the interface using the current configuration, then launch |
| `.\Rustify.exe --marketplace` | Offer to add Marketplace to an existing profile, preserve other custom apps and rebuild |
| `.\Rustify.exe --restore` | Restore the stock interface from a matching backup. Quit Spotify first. Launch Spotify directly afterwards to stay on the stock interface |
| `.\Rustify.exe --version` or `--help` | Show version or command help |

Append `--no-launch` to skip the final launch, for example `.\Rustify.exe --repair --no-launch`. Setup can still prompt and open Spotify for sign-in. This is not an unattended installer.

## Themes, plugins and performance

- Rustify keeps the selected theme, colour scheme, extension list and custom apps. It does not distribute a personal theme, plugin collection, account or Spotify files.
- Repairs include a small [player compatibility script](src/controls.js) when Spicetify's wrapper is present. It supplies missing player element classes used by older widgets such as Trash Bin. It leaves plugin actions and settings to the plugins. A later Spicetify apply can replace this script.
- `--check` lists extensions configured in the INI. Marketplace manages its own list separately. An empty INI list is normal for many Marketplace users.
- Frosty-specific snow, navigation effects, artwork tweaks and the local Bookmark workaround are outside the public launcher. They stay in any profile that already has them.
- Default launches pass `--js-flags=--optimize-for-size` and `--enable-low-end-device-mode`. These are hints. Memory, CPU and page speed vary with hardware, content, animations and extensions. For a fair comparison, quit Spotify completely before changing modes. Separate Windows shortcuts or startup entries may carry their own flags. Rustify does not edit them.

### Task Manager examples

These screenshots from an earlier build show one PC under two conditions. They are illustrations, not performance targets for 2.0.0.

**Spotify minimised**

<img width="910" height="99" alt="Task Manager with Spotify minimised" src="https://github.com/user-attachments/assets/c283e8e6-142a-4ca3-b5c3-6910949fb1c4" />

**Spotify visible**

<img width="913" height="87" alt="Task Manager with Spotify visible" src="https://github.com/user-attachments/assets/67613e7c-b986-4104-a339-a5ba43b1fa9a" />

## Verification and recovery

New installations use the [Spotify desktop installer](https://download.scdn.co/SpotifySetup.exe), [Spicetify CLI 2.46.7](https://github.com/spicetify/cli/releases/tag/v2.46.7) and [Marketplace 1.0.12](https://github.com/spicetify/marketplace/releases/tag/v1.0.12). Rustify checks the Spotify installer for a valid Spotify AB signature and checks downloaded ZIP files against the SHA-256 values in [setup.rs](src/setup.rs). Existing tools and third-party plugins are not reverified. Install extensions only from sources you trust.

Before major updates, back up your Spicetify settings and export Marketplace data separately. Rustify stages its changes under `Rustify-work` in the configuration directory, checks the generated interface and attempts rollback if a file swap fails. Downloaded packages may remain after a failed setup. Restoring Spotify does not uninstall the CLI, delete plugins or remove Rustify.

| Problem | What to do |
| --- | --- |
| Spotify updated | Open Spotify normally once, quit it fully and run `--check`. If needed, run `--repair` with a compatible Spicetify version |
| Missing plugin button | Check the plugin's own settings, try a default theme and test one extension at a time. The file check cannot test every button |
| Download verification failed | Stop and check for an updated Rustify release. Do not bypass verification |
| Repair stopped | Review `Rustify-last.log` if present. If `Rustify-work` remains, preserve it and inspect its `previous` folder before retrying |
| No matching backup | Use a fresh official Spotify desktop installation to obtain matching stock files. Avoid copying backups between versions |

## Build from source

Rust handles setup, verification, repair and launching. JavaScript supplies the widget compatibility fix. Windows PowerShell handles package verification and extraction.

Use stable Rust for Windows x64. With MSVC, install Visual Studio C++ Build Tools and a Windows SDK, then use a developer shell with `rc.exe` on PATH. GNU builds need `windres` or a `WINDRES` environment variable pointing to it.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
.\target\release\rustify.exe --version
```

Run `cargo test --locked -- --ignored` separately to download and check upstream packages in a temporary directory. This does not install them. The Windows workflow also checks JavaScript syntax using Node.js and produces executable artifacts.

For bug reports, include Rustify, Windows, Spotify and Spicetify versions, the theme, affected extensions and steps to reproduce. Redact account data, usernames and paths from logs.

Rustify is an independent community project. Spotify and Spicetify are separate projects with their own terms and licenses.
