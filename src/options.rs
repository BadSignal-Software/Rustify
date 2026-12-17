use super::*;

#[derive(Default)]
pub struct Options {
    pub mode: String,
    pub no_launch: bool,
}
impl Options {
    pub fn parse(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Self> {
        let mut parsed = Self::default();
        for arg in args {
            match arg.to_str() {
                Some("--no-launch") if !parsed.no_launch => parsed.no_launch = true,
                Some(
                    mode @ ("--repair" | "--restore" | "--standard" | "--marketplace" | "--check"
                    | "--help" | "--version"),
                ) if parsed.mode.is_empty() => parsed.mode = mode.into(),
                _ => {
                    return Err(error(
                        "Unknown or conflicting arguments. Use Rustify.exe --help.",
                    ))
                }
            }
        }
        Ok(parsed)
    }
}

// Applied only to the staged Spotify HTML. User theme files stay untouched.
pub fn install_controls(stage: &Path) -> Result<()> {
    let xpui = stage.join("xpui");
    let html_path = xpui.join("index.html");
    let mut html = fs::read_to_string(&html_path)?;
    if !html.contains("spicetifyWrapper.js") || html.contains("helper/rustify-controls.js") {
        return Ok(());
    }
    let Some(at) = html.rfind("</body>") else {
        return Ok(());
    };
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(xpui.join("helper/rustify-controls.js"))?;
    std::io::Write::write_all(&mut f, include_bytes!("controls.js"))?;
    html.insert_str(
        at,
        "<script defer src='helper/rustify-controls.js'></script>\n",
    );
    fs::write(html_path, html)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_flags() {
        let parse = |args: &[&str]| Options::parse(args.iter().map(std::ffi::OsString::from));
        assert!(parse(&["--restore", "--repair"]).is_err());
        assert!(parse(&["--standard", "typo"]).is_err());
        assert!(parse(&["--no-launch", "--repair"]).unwrap().no_launch);
        assert_eq!(parse(&["--check", "--no-launch"]).unwrap().mode, "--check");
    }
    #[test]
    fn alternate_profile() {
        let root = Temp(env::temp_dir().join(format!("Rustify test 音楽 {}", std::process::id())));
        let xp = root.0.join("xpui");
        fs::create_dir_all(xp.join("helper")).unwrap();
        let html = xp.join("index.html");
        let src="<body><script src='helper/spicetifyWrapper.js'></script><script src='extensions/other.js'></script></body>";
        fs::write(&html, src).unwrap();
        fs::write(xp.join("helper/spicetifyWrapper.js"), "test").unwrap();
        assert!(valid(&root.0, true, "[Setting]\ncurrent_theme = Sun"));
        assert!(!valid(&root.0, true, include_str!("defaults.ini")));
        install_controls(&root.0).unwrap();
        install_controls(&root.0).unwrap();
        let page = fs::read_to_string(html).unwrap();
        assert_eq!(page.matches("rustify-controls.js").count(), 1);
        assert!(page.contains("extensions/other.js"));
        fs::write(root.0.join("xpui.spa"), "test").unwrap();
        assert!(!valid(&root.0, false, ""));
    }
}
