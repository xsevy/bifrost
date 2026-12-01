use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const CHROMIUM_DIRS: &[(&str, &str)] = &[
    ("com.google.Chrome", "Google/Chrome"),
    ("com.google.Chrome.beta", "Google/Chrome Beta"),
    ("com.google.Chrome.dev", "Google/Chrome Dev"),
    ("com.google.Chrome.canary", "Google/Chrome Canary"),
    ("com.google.chrome.for.testing", "Google/Chrome for Testing"),
    ("org.chromium.Chromium", "Chromium"),
    ("com.brave.Browser", "BraveSoftware/Brave-Browser"),
    ("com.brave.Browser.beta", "BraveSoftware/Brave-Browser-Beta"),
    (
        "com.brave.Browser.nightly",
        "BraveSoftware/Brave-Browser-Nightly",
    ),
    ("com.microsoft.edgemac", "Microsoft Edge"),
    ("com.microsoft.edgemac.Beta", "Microsoft Edge Beta"),
    ("com.microsoft.edgemac.Dev", "Microsoft Edge Dev"),
    ("com.microsoft.edgemac.Canary", "Microsoft Edge Canary"),
    ("com.vivaldi.Vivaldi", "Vivaldi"),
    ("company.thebrowser.Browser", "Arc/User Data"),
    ("net.imput.helium", "net.imput.helium"),
];

const FIREFOX_DIRS: &[(&str, &str)] = &[
    ("org.mozilla.firefox", "Firefox"),
    ("org.mozilla.firefoxdeveloperedition", "Firefox"),
    ("org.mozilla.nightly", "Firefox"),
    ("org.mozilla.librewolf", "librewolf"),
    ("net.waterfox.waterfox", "Waterfox"),
    ("app.zen-browser.zen", "zen"),
];

pub fn app_support_dir() -> PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join("Library/Application Support")
}

pub enum Engine {
    Chromium(PathBuf),
    Firefox(PathBuf),
}

impl Engine {
    pub fn of(bundle_id: &str) -> Option<Self> {
        find_dir(CHROMIUM_DIRS, bundle_id)
            .map(Engine::Chromium)
            .or_else(|| find_dir(FIREFOX_DIRS, bundle_id).map(Engine::Firefox))
    }
}

pub fn firefox_profile_dir(bundle_id: &str, profile_id: &str) -> Option<PathBuf> {
    match Engine::of(bundle_id)? {
        Engine::Firefox(dir) => Some(app_support_dir().join(dir).join(profile_id)),
        Engine::Chromium(_) => None,
    }
}

pub fn read_parsed<T>(
    path: &Path,
    parse: fn(&str) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.to_string()),
    }
}

fn find_dir(dirs: &[(&str, &str)], bundle_id: &str) -> Option<PathBuf> {
    dirs.iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(bundle_id))
        .map(|(_, dir)| PathBuf::from(dir))
}
