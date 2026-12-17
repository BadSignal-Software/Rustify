use super::*;

fn section(key: &str) -> &'static str {
    match key {
        "version" | "with" => "Backup",
        "extensions" | "custom_apps" => "AdditionalOptions",
        "expose_apis" => "Preprocesses",
        _ => "Setting",
    }
}
fn header(line: &str) -> Option<&str> {
    line.trim_start_matches('\u{feff}')
        .trim()
        .strip_prefix('[')?
        .strip_suffix(']')
        .map(str::trim)
}

pub fn val<'a>(s: &'a str, key: &str) -> &'a str {
    // Spotify prefs are flat. Spicetify can also have user-defined keys in [Patch].
    let mut active = key == "app.last-launched-version";
    for line in s.lines() {
        if let Some(name) = header(line) {
            active = name.eq_ignore_ascii_case(section(key));
        } else if active {
            if let Some((k, v)) = line.trim_start_matches('\u{feff}').split_once('=') {
                if k.trim() == key {
                    return v.trim().trim_matches('"');
                }
            }
        }
    }
    ""
}
pub fn set(s: &str, key: &str, v: &str) -> String {
    let mut active = false;
    let mut pos = 0;
    let mut insert = None;
    for line in s.split_inclusive('\n') {
        if let Some(name) = header(line) {
            active = name.eq_ignore_ascii_case(section(key));
            if active {
                insert = Some(pos + line.len())
            }
        } else if active && line.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            let end = pos + line.trim_end_matches(['\r', '\n']).len();
            let start = pos + line.find('=').unwrap() + 1;
            return format!("{} {v}{}", &s[..start], &s[end..]);
        }
        pos += line.len();
    }
    let nl = if s.contains("\r\n") { "\r\n" } else { "\n" };
    let at = insert.unwrap_or(s.len());
    let mut out = s[..at].to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl)
    }
    if insert.is_none() {
        out.push_str(&format!("[{}]{nl}", section(key)))
    }
    out.push_str(&format!("{key} = {v}{nl}{}", &s[at..]));
    out
}
pub fn market(s: &str) -> bool {
    val(s, "custom_apps")
        .split('|')
        .any(|v| v.trim().eq_ignore_ascii_case("marketplace"))
}
pub fn enable_market(s: &str) -> String {
    if market(s) {
        return s.to_owned();
    }
    let apps = val(s, "custom_apps").trim_matches('|');
    let list = if apps.is_empty() {
        "marketplace".to_string()
    } else {
        format!("{apps}|marketplace")
    };
    set(s, "custom_apps", &list)
}
pub fn same_path(path: &str, expected: &Path) -> bool {
    let path = Path::new(path);
    path == expected
        || (path.is_absolute()
            && path.components().count() == expected.components().count()
            && path
                .components()
                .zip(expected.components())
                .all(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str())))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_patch_and_unicode() {
        let ini="\u{feff}[Setting]\r\ncurrent_theme = 雪 Day\r\n[Patch]\r\nversion = untouched\r\nwith = other\r\n";
        let changed = set(ini, "version", "new");
        assert!(changed.starts_with(ini));
        assert_eq!(val(&changed, "version"), "new");
        assert_eq!(val(&changed, "current_theme"), "雪 Day");
        assert_eq!(val(&set(&changed, "with", "cli"), "with"), "cli");
    }
    #[test]
    fn preserve_custom_apps() {
        let text = "[AdditionalOptions]\nextensions = x.js|y.js\ncustom_apps = lyrics|stats\n";
        assert!(!market(text));
        let new = enable_market(text);
        assert_eq!(val(&new, "custom_apps"), "lyrics|stats|marketplace");
        assert_eq!(val(&new, "extensions"), "x.js|y.js");
        assert_eq!(enable_market(&new), new);
        assert!(market(&enable_market("[Setting]\ncurrent_theme = plain")));
    }
    #[test]
    fn windows_profile_paths() {
        assert!(same_path(
            r"c:\Users\名字\Spotify\",
            Path::new("C:/users/名字/spotify")
        ));
        assert!(!same_path("Spotify", Path::new("C:/Users/Spotify")));
    }
}
