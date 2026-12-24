//! Allgemeine Spieltipps. Zwei Arten:
//! 1. Regeln aus Dateien (data\tips\*.json): Klasse/Volk/Stufe/fehlender Zauber/Item/Fertigkeit -> Text mit Quelle.
//!    So können Tipps für jede Klasse ergänzt werden, ohne Code zu ändern.
//! 2. Dynamische Regeln im Code (Lehrer-Abgleich, Berufsgrenze), die echte Berechnung brauchen.
use crate::snapdata::{money, SnapData};
use crate::{t, tf};
use serde_json::Value;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Tip { pub tag: String, pub text: String, pub src: Option<(String, String)>, pub urgent: bool }

static RULES: Mutex<Option<(Instant, Vec<Value>)>> = Mutex::new(None);

/// Alle Regeln aus data\tips\*.json (alle 10 s neu eingelesen, damit Änderungen sofort greifen)
pub fn rules() -> Vec<Value> {
    let mut g = RULES.lock().unwrap();
    if let Some((t, r)) = g.as_ref() { if t.elapsed() < Duration::from_secs(10) { return r.clone(); } }
    let mut all = vec![];
    if let Ok(rd) = std::fs::read_dir(crate::profile::data_dir().join("tips")) {
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        files.sort();
        for f in files {
            match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string())) {
                Ok(v) => all.extend(v["rules"].as_array().cloned().unwrap_or_default()),
                Err(e) => eprintln!("Tipp-Datei {}: {e}", f.display()),
            }
        }
    }
    *g = Some((Instant::now(), all.clone()));
    all
}

fn strs(v: &Value) -> Vec<&str> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default() }

/// Eine Datei-Regel prüfen; Some(Tipp), wenn sie für diesen Char gilt
pub fn eval_rule(r: &Value, s: &SnapData) -> Option<Tip> {
    let ch = s.ch();
    let (lvl, class) = (s.level(), ch.get("classToken").s());
    let race = if ch.get("raceFile").s().is_empty() { ch.get("race").s() } else { ch.get("raceFile").s() };
    let gold = ch.get("moneyCopper").i();
    let has = |key: &str, val: &str| { let l = strs(&r[key]); l.is_empty() || l.contains(&val) };
    let hasnt = |key: &str, val: &str| !strs(&r[key]).contains(&val);
    if !has("class", class) || !hasnt("not_class", class) || !has("race", race) || !hasnt("not_race", race) { return None; }
    if let Some(f) = r["faction"].as_str() { if ch.get("faction").s() != f && !ch.get("faction").s().is_empty() { return None; } }
    if r["min_level"].as_i64().is_some_and(|m| lvl < m) || r["max_level"].as_i64().is_some_and(|m| lvl > m) { return None; }
    // Klassen-Reittiere (Teufelsross, Schlachtross) stehen im Reittier-Journal, nicht im Zauberbuch
    let mounts = s.db.get("mounts").get("have").arr();
    let knows = |name: &str| s.db.get("spells").arr().iter().any(|x| x.get("name").s() == name) || mounts.iter().any(|m| m.get("name").s() == name);
    if strs(&r["unless_spell"]).iter().any(|n| knows(n)) { return None; }
    let have_item = |name: &str| s.bag_items().iter().chain(s.bank_items().iter()).any(|i| i.get("name").s() == name);
    if strs(&r["unless_item"]).iter().any(|n| have_item(n)) { return None; }
    // sprachunabhängig: Zauber-/Item-IDs
    let ids = |key: &str| -> Vec<i64> { r[key].as_array().map(|a| a.iter().filter_map(|v| v.as_i64()).collect()).unwrap_or_default() };
    if ids("unless_spell_id").iter().any(|id| s.db.get("spells").arr().iter().any(|x| x.get("spellID").i() == *id) || mounts.iter().any(|m| m.get("spell").i() == *id)) { return None; }
    // irgendein Reittier im Journal: Reiten ist gelernt
    if r["unless_mount"].as_bool().unwrap_or(false) && !mounts.is_empty() { return None; }
    if ids("unless_item_id").iter().any(|id| s.bag_items().iter().chain(s.bank_items().iter()).copied().chain(s.db.get("equipment").arr().iter()).any(|i| i.get("id").i() == *id)) { return None; }
    let has_skill = |name: &str| s.db.get("skills").arr().iter().any(|x| x.get("name").s() == name && x.get("rank").i() > 0);
    if strs(&r["unless_skill"]).iter().any(|n| has_skill(n)) { return None; }
    let goal = r["gold_goal"].as_i64().unwrap_or(0) * 10000;
    let need = if goal == 0 { String::new() } else if gold >= goal { t!("Gold reicht ✓", "enough gold ✓").into() } else { tf!("es fehlen {}", "{} missing", money(goal - gold)) };
    let levels_to = (r["target_level"].as_i64().unwrap_or(lvl) - lvl).max(0);
    // Englisch: text_en, falls vorhanden
    let raw = if crate::i18n::en() { r["text_en"].as_str().or(r["text"].as_str())? } else { r["text"].as_str()? };
    let text = raw.replace("{levels_to} Stufen", &format!("{levels_to} {}", if levels_to == 1 { "Stufe" } else { "Stufen" }))
        .replace("{levels_to} levels", &format!("{levels_to} {}", if levels_to == 1 { "level" } else { "levels" }))
        .replace("{level}", &lvl.to_string()).replace("{gold}", &money(gold)).replace("{need_gold}", &need)
        .replace("{gold_pct}", &format!("{:.0}", if goal > 0 { gold as f64 / goal as f64 * 100.0 } else { 0.0 }))
        .replace("{levels_to}", &levels_to.to_string());
    let source = if crate::i18n::en() { r["source_en"].as_str().or(r["source"].as_str()) } else { r["source"].as_str() };
    let src = match (source, r["url"].as_str()) { (Some(n), Some(u)) => Some((n.to_string(), u.to_string())), (None, Some(u)) => Some((u.to_string(), u.to_string())), _ => None };
    Some(Tip { tag: r["tag"].as_str().unwrap_or("TIPP").to_string(), text, src, urgent: r["urgent"].as_bool().unwrap_or(false) })
}

pub fn tips(s: &SnapData) -> Vec<Tip> {
    // Regeldateien werden alle 10 s neu gelesen -> Zeitfenster als Teil des Schlüssels
    static M: std::sync::Mutex<Option<(String, Vec<Tip>)>> = std::sync::Mutex::new(None);
    let win = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 10).unwrap_or(0);
    crate::snapdata::memo(&M, s, &win.to_string(), || tips_calc(s))
}
fn tips_calc(s: &SnapData) -> Vec<Tip> {
    let mut out: Vec<Tip> = rules().iter().filter_map(|r| eval_rule(r, s)).collect();
    let lvl = s.level();
    // --- Klassenlehrer: Zauber, die jetzt lernbar sind
    // Der Lehrer-Stand kann alt sein -> mit dem Zauberbuch abgleichen: jeder Rang steht dort einzeln,
    // also "Ränge bis zu meiner Stufe beim Lehrer" gegen "Ränge im Buch" zählen.
    use std::collections::{BTreeMap, BTreeSet};
    // Name -> Ränge bis zur eigenen Stufe als (Stufe, Kosten); Set, weil mehrere Lehrer denselben Rang führen
    let mut ranks: BTreeMap<String, BTreeSet<(i64, i64)>> = BTreeMap::new();
    for (_, t) in crate::guide::my_trainers(s) {
        if crate::guide::trainer_profession(t).is_some() { continue; }
        for x in t.get("services").arr().iter().filter(|x| x.get("levelReq").i() > 0 && x.get("levelReq").i() <= lvl) {
            ranks.entry(x.get("name").s().to_string()).or_default().insert((x.get("levelReq").i(), x.get("cost").i()));
        }
    }
    let mut learn = vec![]; let mut cost = 0;
    for (name, rs) in &ranks {
        let known = s.db.get("spells").arr().iter().filter(|x| x.get("name").s() == name).count();
        if known < rs.len() { learn.push(name.clone()); cost += rs.iter().skip(known).map(|r| r.1).sum::<i64>(); }
    }
    if !learn.is_empty() {
        out.push(Tip { tag: "LEHRER".into(), text: tf!("Beim Lehrer warten {} Zauber ({}): {}", "{} spells to learn at your trainer ({}): {}", learn.len(), money(cost), learn.join(", ")), src: None, urgent: true });
    } else if lvl % 2 == 0 && s.db.get("trainers").entries().is_empty() {
        out.push(Tip { tag: "LEHRER".into(), text: "Es gibt neue Zauber beim Klassenlehrer. Sprich ihn einmal an, dann weiß ich, welche.".into(), src: None, urgent: false });
    }


    // --- besseres Teil in Taschen/Bank
    if let Some(u) = crate::items::upgrades(s).into_iter().find(|u| u.level_ok) {
        out.push(Tip { tag: "UPGRADE".into(), text: tf!("Zieh {} an, ist besser als {} ({} statt {}). Liegt in: {}", "{} beats {}: equip it! ({} instead of {}, located in: {})", u.name, u.vs, u.why_new, if u.why_old.is_empty() { t!("nichts", "nothing").to_string() } else { u.why_old.clone() }, u.where_), src: None, urgent: true });
    }
    // --- schwächster Platz, für den es etwas Besseres gibt
    if let Some(g) = crate::gear::db() {
        let p = crate::gear::plan(s, g);
        if let Some((r, o)) = p.rows.iter().filter(|r| r.swap).find_map(|r| r.offers.iter().find(|o| o.affordable).or(r.search.first()).map(|o| (r, o))) {
            let slot = crate::snapdata::slot_name(r.slot);
            out.push(Tip { tag: "TAUSCHEN".into(), text: if o.price > 0 { tf!("{slot}: Im AH liegt {} für {}, das ist deutlich besser als deins.", "{slot}: {} is on the AH for {}, clearly better than yours.", o.name, money(o.price)) }
                else { tf!("{slot}: Dein Teil ist zu schwach für Stufe {lvl}. Such im AH nach {}.", "{slot}: your item is weak for level {lvl}. Search the AH for {}.", o.name) }, src: None, urgent: false });
        }
    }
    // --- Questlog fast voll
    let nq = s.db.get("quests").arr().len();
    if nq >= 22 { out.push(Tip { tag: "QUESTLOG".into(), text: tf!("{nq} Quests im Log. Wirf die grauen raus.", "Quest log very full ({nq} quests): abandon grey quests (Quests tab)"), src: None, urgent: false }); }

    // --- Berufe an der Grenze
    for sk in s.db.get("skills").arr() {
        let (r, m) = (sk.get("rank").i(), sk.get("max").i());
        if m > 0 && r >= m && m < 300 && crate::guide::guide_for(sk.get("name").s()).is_some() {
            out.push(Tip { tag: "BERUF".into(), text: tf!("{} ist mit {r}/{m} voll. Ab zum Lehrer.", "{} is at {r}/{m}: learn the next tier at the profession trainer", sk.get("name").s()), src: None, urgent: false });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapdata::SnapData;

    fn snap(src: &str) -> SnapData {
        let db = crate::lua::parse_file(src).remove(crate::profile::ADDON_VAR).expect("GrolloDB");
        SnapData { file: Default::default(), mtime: std::time::SystemTime::now(), db, xp_rate: None }
    }
    fn rules() -> Vec<Value> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/tips");
        std::fs::read_dir(dir).unwrap().flatten()
            .filter_map(|e| serde_json::from_str::<Value>(&std::fs::read_to_string(e.path()).ok()?).ok())
            .flat_map(|f| f["rules"].as_array().cloned().unwrap_or_default()).collect()
    }
    fn riding_tips(s: &SnapData) -> usize {
        let r = rules();
        assert!(r.iter().filter(|x| x["tag"] == "REITEN").count() >= 4, "Regeln nicht gefunden");
        r.iter().filter(|r| r["tag"] == "REITEN").filter_map(|r| eval_rule(r, s)).count()
    }

    #[test]
    fn felsteed_in_mount_journal() {
        let base = r#"GrolloDB = { ["character"] = { ["level"] = 41, ["classToken"] = "WARLOCK", ["raceFile"] = "Troll", ["faction"] = "Horde" }, MOUNTS }"#;
        assert_eq!(riding_tips(&snap(&base.replace("MOUNTS", r#"["mounts"] = { ["have"] = {} }"#))), 1, "Hexer ohne Reittier: Tipp fehlt");
        let with = base.replace("MOUNTS", r#"["mounts"] = { ["have"] = { { ["spell"] = 5784, ["name"] = "Teufelsross beschwören" } } }"#);
        assert_eq!(riding_tips(&snap(&with)), 0, "Teufelsross im Journal: kein Reit-Tipp");
        let other = r#"GrolloDB = { ["character"] = { ["level"] = 41, ["classToken"] = "HUNTER", ["raceFile"] = "Troll", ["faction"] = "Horde" }, ["mounts"] = { ["have"] = { { ["spell"] = 8395, ["name"] = "Smaragdgrüner Raptor" } } } }"#;
        assert_eq!(riding_tips(&snap(other)), 0, "Reittier im Journal: kein Reit-Tipp");
    }

    /// Mit echten Spieldaten: GROLLO_TEST_SNAP=pfad/Grollo.lua
    #[test]
    fn real_snapshot() {
        let Ok(p) = std::env::var("GROLLO_TEST_SNAP") else { return };
        let s = SnapData::load(std::path::Path::new(&p)).expect("Datei");
        assert_eq!(riding_tips(&s), 0, "Reit-Tipp trotz Reittier");
    }
}
