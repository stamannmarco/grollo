//! Sprache der Oberfläche: Deutsch oder Englisch.
//! Reihenfolge: config.txt (lang=de|en), sonst Spielsprache (WTF\Config.wtf, textLocale), sonst Windows-Sprache, sonst Deutsch.
//! Im Code: `t!("Deutsch", "English")` für feste Texte, `tf!("Stufe {n}", "Level {n}")` für Texte mit Werten.
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

static EN: AtomicBool = AtomicBool::new(false);

/// Ist Englisch gewählt?
pub fn en() -> bool { EN.load(Ordering::Relaxed) }
pub fn set_en(v: bool) { EN.store(v, Ordering::Relaxed) }

/// Kürzel der aktuellen Sprache ("de" oder "en")
pub fn code() -> &'static str { if en() { "en" } else { "de" } }

/// Sprache bestimmen. `wow`: WoW-Ordner, falls bekannt (liest dort die Spielsprache)
pub fn init(wow: Option<&Path>) {
    if let Some(l) = crate::profile::config_get("lang") { set_en(l.trim() != "de"); return; }
    if let Ok(l) = std::env::var("GROLLO_LANG") { set_en(l != "de"); return; }
    if let Some(loc) = wow.and_then(game_locale) { set_en(!loc.starts_with("de")); return; }
    if let Some(loc) = system_locale() { set_en(!loc.starts_with("de")); }
}

/// Sprache fest einstellen und in config.txt merken
pub fn choose(english: bool) { set_en(english); crate::profile::config_set("lang", code()); }

/// textLocale aus _forever_\WTF\Config.wtf, z. B. "deDE"
fn game_locale(wow: &Path) -> Option<String> {
    let cfg = std::fs::read_to_string(wow.join(crate::profile::FLAVOR).join("WTF").join("Config.wtf")).ok()?;
    cfg.lines().find_map(|l| l.strip_prefix("SET textLocale ").map(|v| v.trim().trim_matches('"').to_string()))
}

/// Sprache von Windows (Registry), z. B. "de-DE"
fn system_locale() -> Option<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("reg").args(["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])
            .creation_flags(0x0800_0000).output().ok()?;
        let txt = String::from_utf8_lossy(&out.stdout).to_string();
        return txt.lines().find(|l| l.contains("LocaleName")).and_then(|l| l.split_whitespace().last()).map(|s| s.to_string());
    }
    #[cfg(not(windows))]
    { std::env::var("LANG").ok() }
}

/// Fester Text je Sprache
#[macro_export]
macro_rules! t {
    ($de:expr, $en:expr $(,)?) => { if $crate::i18n::en() { $en } else { $de } };
}

/// Text mit Werten je Sprache (wie format!)
#[macro_export]
macro_rules! tf {
    ($de:literal, $en:literal $(, $a:expr)* $(,)?) => { if $crate::i18n::en() { format!($en $(, $a)*) } else { format!($de $(, $a)*) } };
}
