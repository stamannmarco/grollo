//! Wo liegt was: Datenordner der App, WoW-Installation, alle Chars mit Addon-Daten,
//! und Dateien pro Char (Aussehen, Talentplan, Verlauf). Damit läuft die App ohne feste Pfade auf jedem Rechner.
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Name des Addons (Ordner, .toc, SavedVariables-Datei) und seiner Tabelle
pub const ADDON: &str = "Grollo";
pub const ADDON_VAR: &str = "GrolloDB";
/// Vorgänger des Addons (bis App 0.1): Daten werden weiter gelesen, der alte Ordner beim Installieren entfernt
pub const LEGACY_ADDON: &str = "ClaudeSnapshot";
pub const LEGACY_VAR: &str = "ClaudeSnapshotDB";
/// Spielversion im WoW-Ordner
pub const FLAVOR: &str = "_forever_";

/// Datenordner: GROLLO_DATA, sonst `data` neben der exe, sonst (Entwicklung: app\target\release) drei Ebenen höher
pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("GROLLO_DATA") { return PathBuf::from(d); }
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    for c in [exe.join("data"), exe.join("..").join("..").join("..").join("data")] {
        if c.join("dbd").is_dir() { return c.canonicalize().map(strip_unc).unwrap_or(c); }
    }
    exe.join("data")
}
fn strip_unc(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").map(PathBuf::from).unwrap_or_else(|| p.clone())
}

/// config.txt als Text. Das Setup schreibt sie in der Windows-Zeichentabelle, die App in UTF-8:
/// Pfade mit Umlauten müssen in beiden Fällen lesbar sein.
fn config_text() -> Option<String> { Some(decode(std::fs::read(data_dir().join("config.txt")).ok()?)) }
fn decode(b: Vec<u8>) -> String {
    String::from_utf8(b).unwrap_or_else(|e| e.into_bytes().iter().map(|&c| c as char).collect())
}

pub fn config_get(key: &str) -> Option<String> {
    config_text()?.lines()
        .find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string()))
}
pub fn config_set(key: &str, val: &str) {
    let f = data_dir().join("config.txt");
    let mut lines: Vec<String> = config_text().unwrap_or_default().lines().filter(|l| l.split_once('=').map(|(k, _)| k.trim() != key).unwrap_or(true)).map(String::from).collect();
    lines.push(format!("{key}={val}"));
    let _ = std::fs::write(f, lines.join("\n") + "\n");
}

fn is_wow(p: &Path) -> bool { p.join(FLAVOR).is_dir() && p.join("Data").is_dir() }

/// WoW-Ordner: config.txt (wow=…), Registry (Blizzard-Launcher), sonst Laufwerke C–Z absuchen
pub fn wow_dir() -> Option<PathBuf> {
    if let Some(p) = config_get("wow").map(PathBuf::from).filter(|p| is_wow(p)) { return Some(p); }
    for key in [r"HKLM\SOFTWARE\WOW6432Node\Blizzard Entertainment\World of Warcraft", r"HKLM\SOFTWARE\Blizzard Entertainment\World of Warcraft"] {
        let mut cmd = std::process::Command::new("reg");
        cmd.args(["query", key, "/v", "InstallPath"]);
        #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); } // kein Konsolenfenster
        if let Ok(o) = cmd.output() {
            let txt = String::from_utf8_lossy(&o.stdout);
            if let Some(v) = txt.lines().find(|l| l.contains("InstallPath")).and_then(|l| l.split("REG_SZ").nth(1)) {
                let mut p = PathBuf::from(v.trim());
                // InstallPath zeigt oft auf _retail_ o. ä. -> eine Ebene hoch
                if !is_wow(&p) { if let Some(par) = p.parent() { p = par.to_path_buf(); } }
                if is_wow(&p) { config_set("wow", &p.to_string_lossy()); return Some(p); }
            }
        }
    }
    for d in b'C'..=b'Z' {
        for sub in [r"World of Warcraft", r"Program Files (x86)\World of Warcraft", r"Program Files\World of Warcraft", r"Games\World of Warcraft", r"Blizzard\World of Warcraft"] {
            let p = PathBuf::from(format!("{}:\\{sub}", d as char));
            if is_wow(&p) { config_set("wow", &p.to_string_lossy()); return Some(p); }
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub struct CharFile { pub name: String, pub realm: String, pub file: PathBuf, pub modified: std::time::SystemTime }
impl CharFile { pub fn key(&self) -> String { format!("{}-{}", self.name, self.realm) } }

/// SavedVariables-Datei des Addons in einem Char-Ordner: Grollo.lua, sonst die des Vorgängers
pub fn snapshot_file(sv_dir: &Path) -> Option<PathBuf> {
    [ADDON, LEGACY_ADDON].iter().map(|a| sv_dir.join(format!("{a}.lua"))).find(|f| f.is_file())
}

/// Alle Chars mit Addon-Daten, neuester zuerst
pub fn list_chars(wow: &Path) -> Vec<CharFile> {
    let dirs = |p: &Path| std::fs::read_dir(p).ok().into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.path()).collect::<Vec<_>>();
    let mut out = vec![];
    for acc in dirs(&wow.join(FLAVOR).join("WTF").join("Account")) { for realm in dirs(&acc) { for chr in dirs(&realm) {
        let Some(f) = snapshot_file(&chr.join("SavedVariables")) else { continue };
        if let Ok(m) = f.metadata().and_then(|m| m.modified()) {
            let nm = |p: &Path| p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            out.push(CharFile { name: nm(&chr), realm: nm(&realm), file: f, modified: m });
        }
    } } }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

/// Ordner für Dateien eines Chars (data\chars\<Name-Realm>)
pub fn char_dir(key: &str) -> PathBuf {
    let safe: String = key.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    let d = data_dir().join("chars").join(safe);
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Schlüssel des aktuell gewählten Chars (für Talentplan & Co. aus der Bibliothek heraus)
static CURRENT: Mutex<String> = Mutex::new(String::new());
static TALENT_CACHE: Mutex<Option<(String, Option<String>)>> = Mutex::new(None);
pub fn set_current(key: &str) { *CURRENT.lock().unwrap() = key.to_string(); *TALENT_CACHE.lock().unwrap() = None; }
pub fn current() -> String { CURRENT.lock().unwrap().clone() }

/// Importierter Talent-Code des aktuellen Chars (gecacht, die Oberfläche fragt jeden Frame)
pub fn talent_code() -> Option<String> {
    let key = current();
    if key.is_empty() { return None; }
    let mut c = TALENT_CACHE.lock().unwrap();
    if let Some((k, v)) = c.as_ref() { if *k == key { return v.clone(); } }
    let v = std::fs::read_to_string(char_dir(&key).join("talents.txt")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    *c = Some((key, v.clone()));
    v
}
pub fn set_talent_code(code: Option<&str>) {
    let key = current();
    let f = char_dir(&key).join("talents.txt");
    match code { Some(c) => { let _ = std::fs::write(f, c); } None => { let _ = std::fs::remove_file(f); } }
    *TALENT_CACHE.lock().unwrap() = None;
}

pub fn is_wow_dir(p: &Path) -> bool { is_wow(p) }

/// Mitgeliefertes Addon (neben der exe oder, in der Entwicklung, neben data\)
pub fn addon_source() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let mut c = vec![exe.join("addon").join(ADDON)];
    if let Some(p) = data_dir().parent() { c.push(p.join("addon").join(ADDON)); }
    c.into_iter().find(|p| p.join(format!("{ADDON}.toc")).is_file())
}
fn toc_version(dir: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(format!("{name}.toc"))).ok()?.lines().find_map(|l| l.strip_prefix("## Version:").map(|v| v.trim().to_string()))
}
fn addons_dir(wow: &Path) -> PathBuf { wow.join(FLAVOR).join("Interface").join("AddOns") }
pub fn addon_dir(wow: &Path) -> PathBuf { addons_dir(wow).join(ADDON) }
/// Liegt noch das Vorgänger-Addon im Spiel? (würde sonst doppelt Plunder verkaufen usw.)
pub fn legacy_addon_installed(wow: &Path) -> bool { addons_dir(wow).join(LEGACY_ADDON).join(format!("{LEGACY_ADDON}.toc")).is_file() }
/// Ist Version a neuer als b? ("0.10.3" > "0.10.2", Teil für Teil als Zahl)
pub fn version_newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| v.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    let (x, y) = (parts(a), parts(b));
    for i in 0..x.len().max(y.len()) {
        let (m, n) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        if m != n { return m > n; }
    }
    false
}
/// Mitgeliefertes Addon installieren? Nur wenn im Spiel keins liegt oder das mitgelieferte neuer ist.
/// Nie zurückstufen: ein neueres Addon im Spiel bleibt, auch wenn die App ein älteres dabeihat.
pub fn addon_needs_update(have: Option<&str>, ship: Option<&str>) -> bool {
    match (have, ship) { (_, None) => false, (None, Some(_)) => true, (Some(h), Some(s)) => version_newer(s, h) }
}
/// (installierte Version, mitgelieferte Version)
pub fn addon_versions(wow: &Path) -> (Option<String>, Option<String>) {
    (toc_version(&addon_dir(wow), ADDON), addon_source().and_then(|s| toc_version(&s, ADDON)))
}
fn copy_dir(src: &Path, dst: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let mut n = 0;
    for e in std::fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.is_dir() { n += copy_dir(&p, &dst.join(e.file_name()))?; continue; }
        if matches!(p.extension().and_then(|x| x.to_str()).map(|x| x.to_ascii_lowercase()).as_deref(), Some("toc" | "lua" | "xml" | "tga" | "blp")) {
            std::fs::copy(&p, dst.join(e.file_name())).map_err(|e| crate::tf!("kopieren: {e}", "copy: {e}"))?;
            n += 1;
        }
    }
    Ok(n)
}
/// Addon in den WoW-Ordner kopieren; das Vorgänger-Addon wird dabei entfernt
pub fn install_addon(wow: &Path) -> Result<String, String> {
    let src = addon_source().ok_or_else(|| crate::tf!("Addon-Ordner fehlt neben der App (addon\\{ADDON})", "Addon folder missing next to the app (addon\\{ADDON})"))?;
    let dst = addon_dir(wow);
    let n = copy_dir(&src, &dst)?;
    let mut msg = crate::tf!("Addon installiert ({n} Dateien)", "Addon installed ({n} files)");
    if legacy_addon_installed(wow) {
        match std::fs::remove_dir_all(addons_dir(wow).join(LEGACY_ADDON)) {
            Ok(()) => msg += crate::t!(", Vorgängerversion entfernt", ", previous version removed"),
            Err(e) => msg += &crate::tf!(", Vorgängerversion bitte von Hand löschen: Interface\\AddOns\\{LEGACY_ADDON} ({e})", ", please delete the previous version by hand: Interface\\AddOns\\{LEGACY_ADDON} ({e})"),
        }
    }
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_umlaute() {
        assert_eq!(decode("wow=D:\\Größe".as_bytes().to_vec()), "wow=D:\\Größe");
        assert_eq!(decode(b"wow=D:\\Gr\xf6\xdfe".to_vec()), "wow=D:\\Größe", "vom Setup geschrieben");
    }
    #[test]
    fn versions() {
        assert!(version_newer("0.10.3", "0.10.2"));
        assert!(version_newer("0.10.10", "0.10.9"));
        assert!(version_newer("1.0", "0.99.9"));
        assert!(!version_newer("0.10.2", "0.10.3"));
        assert!(!version_newer("0.10.2", "0.10.2"));
        assert!(addon_needs_update(None, Some("0.10.2")));
        assert!(addon_needs_update(Some("0.10.2"), Some("0.10.3")));
        assert!(!addon_needs_update(Some("0.10.3"), Some("0.10.2")), "nie zurückstufen");
        assert!(!addon_needs_update(Some("0.10.3"), Some("0.10.3")));
        assert!(!addon_needs_update(Some("0.10.3"), None));
    }
}

/// Verlauf (Stufe/EP über die Zeit): eine Zeile JSON je Stand, pro Char
pub fn history_file(key: &str) -> PathBuf {
    config_get("history").map(PathBuf::from).unwrap_or_else(|| char_dir(key).join("history.jsonl"))
}
