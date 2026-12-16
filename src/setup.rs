//! First-run downloads for the regular per-user Windows installation.
use super::*;
use std::time::{Duration, Instant};
const SPOTIFY: &str = "https://download.scdn.co/SpotifySetup.exe";
const CLI: &str =
    "https://github.com/spicetify/cli/releases/download/v2.46.7/spicetify-2.46.7-windows-x64.zip";
const CLI_SHA: &str = "c5a723d31eae529ba13f6922a7a027124238c7f3da7edd182a73eab03c447e9e";
const MARKET: &str =
    "https://github.com/spicetify/marketplace/releases/download/v1.0.12/marketplace.zip";
const MARKET_SHA: &str = "43c8ccff189636cf2a8e8b5ca77e87487d22599ff8dc53b692170f92cbbb4e16";
fn verified(url: &str, path: &Path, hash: &str) -> Result<()> {
    let system = dir("SystemRoot")?.join("System32");
    let ok = Command::new(system.join("curl.exe"))
        .args([
            "-q",
            "-fLsS",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "20",
            "--max-time",
            "240",
            "--retry",
            "2",
            "-o",
        ])
        .arg(path)
        .arg(url)
        .status()?;
    demand(
        ok.success(),
        &format!("Could not download {url}. Check the connection and try again."),
    )?;
    let check = if hash.is_empty() {
        demand(url == SPOTIFY, "Unknown installer.")?;
        r#"$s=Get-AuthenticodeSignature -LiteralPath $env:RUSTIFY_FILE; if($s.Status -ne 'Valid' -or $s.SignerCertificate.GetNameInfo('SimpleName',$false) -ne 'Spotify AB'){exit 2}"#
    } else {
        r#"$f=[IO.File]::OpenRead($env:RUSTIFY_FILE);try{$sha=[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($f)).Replace('-','');if($sha -ne $env:RUSTIFY_SHA){exit 3}}finally{$f.Dispose()}"#
    };
    let ok = Command::new(system.join("WindowsPowerShell/v1.0/powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(format!(
            "$ErrorActionPreference='Stop';$env:PSModulePath=Join-Path $PSHOME 'Modules';{check}"
        ))
        .env("RUSTIFY_FILE", path)
        .env("RUSTIFY_SHA", hash)
        .status()?;
    demand(ok.success(),&format!("The download did not pass publisher or SHA-256 verification. Nothing from {url} was installed."))
}
fn temp(parent: &Path) -> Result<Temp> {
    fs::create_dir_all(parent)?;
    let path = parent.join(format!("Rustify-setup-{}", std::process::id()));
    fs::create_dir(&path)?;
    Ok(Temp(path))
}
fn package(path: &Path, cli: bool) -> Result<()> {
    let tmp = temp(path.parent().unwrap())?;
    let archive = tmp.0.join("release.zip");
    let unpack = tmp.0.join("unpacked");
    fs::create_dir(&unpack)?;
    if cli {
        verified(CLI, &archive, CLI_SHA)?
    } else {
        verified(MARKET, &archive, MARKET_SHA)?
    }
    let ok = Command::new(dir("SystemRoot")?.join("System32/tar.exe"))
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&unpack)
        .status()?;
    demand(ok.success(), "Failed to unpack the release.")?;
    let src = if cli {
        unpack
    } else {
        unpack.join("marketplace-dist")
    };
    let files: &[&str] = if cli {
        &["spicetify.exe", "jsHelper/spicetifyWrapper.js"]
    } else {
        &["extension.js", "index.js", "manifest.json", "style.css"]
    };
    demand(
        files.iter().all(|p| src.join(p).is_file()),
        "Missing files in the downloaded release.",
    )?;
    if path.exists() {
        demand(path.is_dir() && fs::read_dir(path)?.next().is_none(),&format!("Incomplete installation in {}. Existing files were preserved. Rename this folder and retry.",path.display()))?;
        fs::remove_dir(path)?;
    }
    fs::rename(src, path)
}
fn version_ready(app: &Path) -> bool {
    app.join("Spotify.exe").is_file()
        && !val(
            &fs::read_to_string(app.join("prefs")).unwrap_or_default(),
            "app.last-launched-version",
        )
        .is_empty()
}
pub fn prepare(app: &Path, cfg: &Path, cli: &Path) -> Result<bool> {
    let spotify = app.join("Spotify.exe");
    let ini = cfg.join("config-xpui.ini");
    let market = cfg.join("CustomApps/marketplace");
    let need_spotify = !spotify.is_file();
    let need_cli = !cli.is_file();
    let need_market = !market.join("extension.js").is_file() || !market.join("index.js").is_file();
    let old = if ini.exists() {
        fs::read_to_string(&ini)?
    } else {
        String::new()
    };
    if !old.is_empty() && Path::new(val(&old, "spotify_path")) != app {
        return Err(error("Your existing Spicetify config points to a different Spotify installation. Rustify supports the standard desktop path and left that config unchanged."));
    }
    let missing = !val(&old, "custom_apps")
        .split('|')
        .any(|s| s.trim() == "marketplace");
    if !need_spotify && !need_cli && !need_market && !missing && version_ready(app) {
        return Ok(true);
    }
    let mut tasks = Vec::new();
    if need_spotify {
        tasks.push("Install the official Spotify desktop app for this Windows user.")
    }
    if need_cli {
        tasks.push("Download Spicetify CLI 2.46.7 from GitHub.")
    }
    if need_market {
        tasks.push("Download Marketplace 1.0.12 from GitHub.")
    }
    if missing {
        tasks.push("Enable Marketplace in Spicetify.")
    }
    if !tasks.is_empty() && message(&format!("Rustify first setup\n\n{}\n\nSpotify will handle your sign-in. Rustify never asks for your password.\n\nContinue?",tasks.join("\n")),0x24)!=6{return Ok(false)}
    if need_spotify {
        let tmp = temp(&dir("LOCALAPPDATA")?.join("Rustify"))?;
        let setup = tmp.0.join("SpotifySetup.exe");
        println!("  Downloading the official Spotify installer...");
        verified(SPOTIFY, &setup, "")?;
        let mut installer = Command::new(&setup).current_dir(&tmp.0).spawn()?;
        let deadline = Instant::now() + Duration::from_secs(300);
        while !spotify.is_file() && Instant::now() < deadline {
            if let Some(result) = installer.try_wait()? {
                demand(result.success(), "Spotify installation did not finish.")?;
            }
            std::thread::sleep(Duration::from_millis(750));
        }
        demand(
            spotify.is_file(),
            "Spotify is still installing or was cancelled. Run Rustify again after setup finishes.",
        )?;
        let _ = installer.try_wait();
    }
    if need_spotify || !version_ready(app) {
        if !need_spotify && !running()? {
            Command::new(&spotify).current_dir(app).spawn()?;
        }
        loop {
            if message("Finish Spotify setup, sign in inside Spotify, and quit it using its tray icon. Click OK when done. You can also cancel and run Rustify again later.",0x41)!=1{return Ok(false)}
            if version_ready(app) && !running()? {
                break;
            }
        }
    }
    if need_cli {
        println!("  Installing Spicetify...");
        package(cli.parent().unwrap(), true)?;
    }
    fs::create_dir_all(cfg)?;
    if need_market {
        println!("  Installing Marketplace...");
        package(&market, false)?;
    }
    if old.is_empty() {
        let theme = cfg.join("Themes/marketplace");
        fs::create_dir_all(&theme)?;
        if !theme.join("color.ini").exists() {
            fs::write(theme.join("color.ini"), "[Marketplace]\r\n")?
        }
        let mut template = include_str!("defaults.ini").to_string();
        template = set(&template, "spotify_path", &app.display().to_string());
        template = set(
            &template,
            "prefs_path",
            &app.join("prefs").display().to_string(),
        );
        fs::write(&ini, template)?;
    } else if missing {
        demand(old.lines().any(|line|line.split_once('=').is_some_and(|(key,_)|key.trim()=="custom_apps")),"Your Spicetify config lacks custom_apps. Regenerate the config using the official CLI.")?;
        let existing = val(&old, "custom_apps").trim_matches('|');
        let new = if existing.is_empty() {
            "marketplace".to_owned()
        } else {
            format!("{existing}|marketplace")
        };
        let back = cfg.join("config-before-rustify.ini");
        if !back.exists() {
            fs::copy(&ini, back)?;
        }
        fs::write(&ini, set(&old, "custom_apps", &new))?;
    }
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "downloads verified releases into an isolated temporary directory"]
    fn release_files() {
        let root = temp(&env::temp_dir()).unwrap();
        verified(SPOTIFY, &root.0.join("SpotifySetup.exe"), "").unwrap();
        package(&root.0.join("cli"), true).unwrap();
        package(&root.0.join("market"), false).unwrap();
    }
}
