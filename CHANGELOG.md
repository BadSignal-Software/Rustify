# Rustify release notes

## 2.0.0 — Windows x64

### Upgrading

Replace Rustify.exe. Existing healthy profiles open as before. Quit Spotify and run `.\Rustify.exe --repair` once to install the optional player compatibility changes on an existing profile.

### Changes

- Fresh setup still includes Marketplace. Existing profiles can keep Marketplace disabled. Use `--marketplace` to add it without replacing the other custom apps.
- Settings updates respect INI sections, including unrelated keys in the Patch section. New configuration changes are committed with the staged interface.
- Added support for absolute, same-drive Spicetify configuration directories, Windows path case differences and Unicode archive destinations.
- Added a theme-independent compatibility script for the newer Spotify player widget. It restores the older lookup classes when missing, without installing individual extensions.
- Added command help, version output, argument conflict checks and clearer diagnostics for profiles without Marketplace.
- Expanded local tests and added Windows Server 2022 and 2025 build jobs to the GitHub workflow.

### Limits

This is a Windows launcher. Performance depends on Spotify and the user's customisations. The public build excludes private Frosty changes and plugin-specific Bookmark code. Use `--standard` to troubleshoot launch flag issues. Compatibility with every Spotify update, custom theme and plugin is not guaranteed.

## Earlier builds

- Introduced the embedded Windows icon, memory-saving launch options, setup and repair for the standard Spotify desktop installation with Spicetify and Marketplace.
