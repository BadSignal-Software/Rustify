//! Rustify for the Windows desktop client. Build with cargo build --release.
mod setup;
use std::{
    env, fs,
    io::{self, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = io::Result<T>;
fn error(msg: &str) -> io::Error {
    io::Error::other(msg)
}
fn demand(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(error(msg))
    }
}
fn dir(key: &str) -> Result<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .ok_or(error("Windows profile path is missing."))
}
mod config;
use config::*;
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, msg: *const u16, title: *const u16, flags: u32) -> i32;
}
fn message(s: &str, flags: u32) -> i32 {
    let wide = |x: &str| x.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, wide(s).as_ptr(), wide("Rustify").as_ptr(), flags) }
}
fn running() -> Result<bool> {
    let out = Command::new(dir("SystemRoot")?.join("System32/tasklist.exe"))
        .args(["/FI", "IMAGENAME eq Spotify.exe", "/NH", "/FO", "CSV"])
        .creation_flags(0x08000000)
        .output()?;
    demand(
        out.status.success(),
        "Could not check whether Spotify is open.",
    )?;
    Ok(String::from_utf8_lossy(&out.stdout)
        .to_ascii_lowercase()
        .contains("spotify.exe"))
}
fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    use std::os::windows::fs::MetadataExt;
    let m = fs::symlink_metadata(from)?;
    demand(
        m.file_attributes() & 0x400 == 0,
        "Linked theme or extension directories need manual setup.",
    )?;
    if m.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let e = entry?;
            copy_tree(&e.path(), &to.join(e.file_name()))?;
        }
    } else {
        fs::copy(from, to)?;
    }
    Ok(())
}
fn contains(path: &Path, needle: &str) -> Result<bool> {
    let mut f = fs::File::open(path)?;
    let mut buf = vec![0; 65536 + needle.len()];
    let mut keep = 0;
    loop {
        let n = f.read(&mut buf[keep..])?;
        if n == 0 {
            return Ok(false);
        }
        let size = keep + n;
        if buf[..size]
            .windows(needle.len())
            .any(|x| x == needle.as_bytes())
        {
            return Ok(true);
        }
        keep = size.min(needle.len() - 1);
        buf.copy_within(size - keep..size, 0);
    }
}
fn valid(apps: &Path, deep: bool, config: &str) -> bool {
    let x = apps.join("xpui");
    let html = fs::read_to_string(x.join("index.html")).unwrap_or_default();
    if apps.join("xpui.spa").exists() || html.is_empty() {
        return false;
    }
    if val(config, "expose_apis") != "0"
        && !(html.contains("spicetifyWrapper.js") && x.join("helper/spicetifyWrapper.js").is_file())
    {
        return false;
    }
    if !market(config) {
        return true;
    }
    html.contains("extensions/marketplace/extension.js")
        && html.contains("spicetifyWrapper.js")
        && x.join("helper/spicetifyWrapper.js").is_file()
        && x.join("extensions/marketplace/extension.js").is_file()
        && x.join("spicetify-routes-marketplace.js").is_file()
        && (!deep
            || ["xpui-modules.js", "xpui-snapshot.js", "xpui.js"]
                .iter()
                .any(|p| {
                    contains(&x.join(p), "spicetify-routes-marketplace").unwrap_or(false)
                        && contains(&x.join(p), "/marketplace/").unwrap_or(false)
                }))
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn commit(root: &Path, changes: Vec<(PathBuf, PathBuf)>) -> Result<()> {
    let old = root.join("previous");
    fs::create_dir(&old)?;
    let mut done = Vec::new();
    let result = (|| -> Result<()> {
        for (src, dest) in changes {
            if dest.exists() {
                let target = old.join(dest.file_name().unwrap());
                fs::rename(&dest, &target)?;
                done.push((target, dest.clone()));
            }
            fs::rename(&src, &dest)?;
            done.push((dest, src));
        }
        Ok(())
    })();
    if let Err(e) = result {
        for (src, dest) in done.iter().rev() {
            fs::rename(src, dest).map_err(|_| {
                error(&format!(
                    "Rollback interrupted. Keep the recovery folder at {}",
                    root.display()
                ))
            })?;
        }
        return Err(e);
    }
    Ok(())
}
// These are hints for Spotify's embedded Chromium and V8. Neither is a heap cap.
fn playback_flags(mode: &str) -> &'static [&'static str] {
    match mode {
        "" | "--repair" | "--marketplace" => &[
            "--js-flags=--optimize-for-size",
            "--enable-low-end-device-mode",
        ],
        _ => &[],
    }
}

mod options;
use options::*;
fn run() -> Result<()> {
    let options = Options::parse(env::args_os().skip(1))?;
    let mode = options.mode.as_str();
    if mode == "--help" {
        println!("Rustify {}\nRustify.exe [--standard | --check | --repair | --marketplace | --restore] [--no-launch]\nSee README.md for setup and recovery.",env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if mode == "--version" {
        println!("Rustify {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let profile = dir("APPDATA")?;
    let app = profile.join("Spotify");
    let apps = app.join("Apps");
    let cfg = env::var_os("SPICETIFY_CONFIG")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| profile.join("spicetify"));
    demand(
        cfg.is_absolute(),
        "SPICETIFY_CONFIG must point to an absolute configuration directory.",
    )?;
    let ini = cfg.join("config-xpui.ini");
    let cli = dir("LOCALAPPDATA")?.join("spicetify/spicetify.exe");
    let spotify = app.join("Spotify.exe");
    let before = match fs::read_to_string(&ini) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(error(&format!("Cannot read {}: {e}", ini.display()))),
    };
    let old = before.as_deref().unwrap_or("");
    if before.is_some() {
        demand(
            !old.trim().is_empty(),
            "Empty Spicetify config. Check config-xpui.ini before continuing.",
        )?;
        demand(same_path(val(old,"spotify_path"),&app),"Your configuration points to another Spotify installation. Only the regular per-user Windows desktop path is supported.")?;
        demand(
            val(old, "prefs_path").is_empty()
                || same_path(val(old, "prefs_path"), &app.join("prefs")),
            "Custom Spotify prefs paths are unsupported. Your configuration was left unchanged.",
        )?;
    }
    let config = if matches!(mode, "--check" | "--restore") {
        demand(
            before.is_some() && spotify.is_file(),
            "Spotify or Spicetify configuration missing. Run Rustify normally to set up.",
        )?;
        old.to_owned()
    } else {
        let Some(s) = setup::prepare(&app, &cfg, &cli, old, mode == "--marketplace")? else {
            return Ok(());
        };
        s
    };
    let prefs = fs::read_to_string(app.join("prefs"))?;
    let version = val(&prefs, "app.last-launched-version");
    demand(
        !version.is_empty(),
        "Open Spotify normally once, sign in, then close it.",
    )?;
    let same = val(&config, "version") == version;
    let fresh = apps.join("xpui.spa").is_file();
    let ready = same && valid(&apps, mode == "--check", &config);
    if mode == "--check" {
        println!(
            "Spotify {version}   |   {}   |   interface {}",
            val(&config, "current_theme"),
            if ready { "ready" } else { "need repair" }
        );
        println!(
            "Marketplace: {} | CLI installed: {} | INI extensions (excludes Marketplace): {}",
            market(&config),
            cli.is_file(),
            val(&config, "extensions")
        );
        return demand(
            ready,
            "Interface validation failed. Check the Spotify version and run --repair.",
        );
    }
    if matches!(mode, "--repair" | "--restore" | "--marketplace") || !ready {
        let restore = mode == "--restore";
        if restore && fresh {
            return Ok(());
        }
        demand(
            same || fresh,
            "No matching Spotify backup. Open Spotify normally after updating and retry.",
        )?;
        demand(
            restore || cli.is_file(),
            "Spicetify CLI missing. Run Rustify normally to install it.",
        )?;
        demand(
            cfg.components().next() == app.components().next(),
            "Repair requires Spotify and Spicetify settings on the same drive.",
        )?;
        demand(
            restore || !market(&config) || val(&config, "expose_apis") != "0",
            "Marketplace requires expose_apis = 1 in [Preprocesses]. Settings left unchanged.",
        )?;
        println!("\n  RUSTIFY   /   Spotify Desktop + Spicetify\n\n  Spotify {version}\n");
        while running()? {
            if options.no_launch {
                return Err(error(
                    "Spotify is running. Quit Spotify before repairing or restoring.",
                ));
            }
            if message("Quit Spotify from its tray menu, then click Retry. Your music will stop when you quit.",0x35)!=4{return Ok(())}
        }
        let tmp = cfg.join("Rustify-work");
        fs::create_dir(&tmp).map_err(|_|error("Rustify is busy or a previous repair was interrupted. Check the Rustify-work folder in your Spicetify settings."))?;
        let guard = Temp(tmp.clone());
        let work = tmp.join("Spotify");
        let stage = work.join("Apps");
        let sc = tmp.join("spicetify");
        fs::create_dir_all(&stage)?;
        fs::create_dir(&sc)?;
        let source = if fresh {
            apps.clone()
        } else {
            cfg.join("Backup")
        };
        for f in ["xpui.spa", "login.spa"] {
            fs::copy(source.join(f), stage.join(f)).map_err(|e| {
                error(&format!(
                    "Cannot stage {}: {e}. Check your Spotify backup.",
                    source.join(f).display()
                ))
            })?;
        }
        for item in fs::read_dir(&apps)? {
            let file = item?;
            if !["xpui", "login", "xpui.spa", "login.spa"]
                .iter()
                .any(|&s| file.file_name() == s)
            {
                copy_tree(&file.path(), &stage.join(file.file_name()))?;
            }
        }
        let mut changes = vec![(stage.clone(), apps.clone())];
        if !restore {
            println!("  Preparing an isolated copy of the Spotify interface...");
            for f in ["Spotify.exe", "Spotify.dll", "v8_context_snapshot.bin"] {
                fs::copy(app.join(f), work.join(f))?;
            }
            fs::write(
                work.join("prefs"),
                format!("app.last-launched-version=\"{version}\"\r\n"),
            )?;
            for d in ["CustomApps", "Themes", "Extensions"] {
                if cfg.join(d).is_dir() {
                    copy_tree(&cfg.join(d), &sc.join(d))?;
                }
            }
            let mut local = config.clone();
            for (k, v) in [
                ("spotify_path", work.display().to_string()),
                ("prefs_path", work.join("prefs").display().to_string()),
                ("version", String::new()),
                ("with", String::new()),
                ("check_spicetify_update", "0".into()),
            ] {
                local = set(&local, k, &v);
            }
            let temp_ini = sc.join("config-xpui.ini");
            fs::write(&temp_ini, local)?;
            // The CLI resolves caches separately from its ini and theme directories.
            let isolated = || {
                let mut cmd = Command::new(&cli);
                cmd.env("APPDATA", &tmp)
                    .env("USERPROFILE", &tmp)
                    .env("HOME", &tmp)
                    .env("SPICETIFY_CONFIG", &sc)
                    .env("GOMEMLIMIT", "100MiB")
                    .env("GOMAXPROCS", "2")
                    .current_dir(&work)
                    .stdin(Stdio::null())
                    .creation_flags(0x08000000);
                cmd
            };
            let where_cfg = isolated().arg("-c").output()?;
            demand(
                Path::new(String::from_utf8_lossy(&where_cfg.stdout).trim()) == temp_ini,
                "Spicetify did not select the isolated configuration.",
            )?;
            println!("  Applying your plugins and theme. This can take a minute...");
            let out = isolated().args(["backup", "apply", "-n"]).output()?;
            let status = format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            let _ = fs::write(cfg.join("Rustify-last.log"), &status);
            let generated = fs::read_to_string(&temp_ini)?;
            demand(
                out.status.success() && !status.contains(" error "),
                "Spicetify reported an error. See Rustify-last.log in your Spicetify folder.",
            )?;
            demand(
                val(&generated, "version") == version,
                "The Spotify version in the new backup differs from the running version.",
            )?;
            demand(
                sc.join("Backup/xpui.spa").is_file()
                    && sc.join("Backup/login.spa").is_file()
                    && sc.join("Extracted").is_dir(),
                "Spicetify did not create the expected isolated backup and extracted folders.",
            )?;
            demand(valid(&stage,true,&config),"Staged Spicetify interface or selected Marketplace routes failed verification. Spotify was left unchanged.")?;
            install_controls(&stage)?;
            fs::write(
                &temp_ini,
                set(
                    &set(&config, "version", version),
                    "with",
                    val(&generated, "with"),
                ),
            )?;
            for d in ["Backup", "Extracted", "config-xpui.ini"] {
                changes.push((sc.join(d), cfg.join(d)));
            }
        }
        demand(
            !running()?
                && match fs::read_to_string(&ini) {
                    Ok(now) => Some(now) == before,
                    Err(e) => e.kind() == io::ErrorKind::NotFound && before.is_none(),
                }
                && val(
                    &fs::read_to_string(app.join("prefs"))?,
                    "app.last-launched-version",
                ) == version,
            "Spotify or its settings changed. Close Spotify and try again.",
        )?;
        println!("  Saving verified files...");
        if let Err(e) = commit(&tmp, changes) {
            std::mem::forget(guard);
            return Err(e);
        }
        drop(guard);
    }
    if !options.no_launch {
        Command::new(spotify)
            .args(playback_flags(mode))
            .current_dir(app)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        if !env::args_os()
            .skip(1)
            .any(|arg| arg == "--check" || arg == "--no-launch")
        {
            message(&e.to_string(), 0x10);
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_switches_are_optional() {
        assert_eq!(
            playback_flags(""),
            &[
                "--js-flags=--optimize-for-size",
                "--enable-low-end-device-mode"
            ]
        );
        assert_eq!(playback_flags("--repair"), playback_flags(""));
        for command in ["--standard", "--restore", "--check"] {
            assert!(playback_flags(command).is_empty());
        }
    }
    #[test]
    fn keeps_themes_and_extensions() {
        let cfg = "[Setting]\ncurrent_theme = Custom\n[AdditionalOptions]\nextensions = a.js|b.js\n[Backup]\nversion = 1.2\n";
        let changed = set(cfg, "version", "1.3");
        assert_eq!(val(&changed, "current_theme"), "Custom");
        assert_eq!(val(&changed, "extensions"), "a.js|b.js");
        assert_eq!(val(&changed, "version"), "1.3");
    }
    #[test]
    fn rollback_on_failure() {
        let tmp = Temp(env::temp_dir().join(format!("rustify-test-{}", std::process::id())));
        fs::create_dir(&tmp.0).unwrap();
        let a = tmp.0.join("original");
        let b = tmp.0.join("replacement");
        fs::write(&a, b"old").unwrap();
        fs::write(&b, b"new").unwrap();
        assert!(commit(
            &tmp.0,
            vec![
                (b.clone(), a.clone()),
                (tmp.0.join("missing"), tmp.0.join("second"))
            ]
        )
        .is_err());
        assert_eq!(fs::read(a).unwrap(), b"old");
        assert_eq!(fs::read(b).unwrap(), b"new");
    }
}
