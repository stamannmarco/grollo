//! Addon-Daten (Grollo.lua) für die Oberfläche: Zugriff, eigene Auswertungen (EP pro Stunde, Stufenzeiten) und Hinweise.
//! Grollo braucht keine anderen Addons: alles, was hier steht, sammelt das Grollo-Addon selbst.
use crate::character::Equip;
use crate::lua::{self, Lv};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use crate::{t, tf};

pub struct SnapData {
    pub file: PathBuf,
    pub mtime: SystemTime,
    pub db: Lv,
    /// EP pro Stunde aus den letzten Sitzungen (None auf Maximalstufe oder ohne genug Spielzeit)
    pub xp_rate: Option<f64>,
}

/// Hemd und Wappenrock: rein kosmetisch, zählen nicht als "leer"
const COSMETIC_SLOTS: [i64; 2] = [4, 19];
/// Seelensplitter (Item-ID, sprachunabhängig)
pub const SOUL_SHARD: i64 = 6265;

/// Name eines Ausrüstungsplatzes (slotId 1–19 wie im Spiel)
pub fn slot_name(id: i64) -> &'static str {
    if crate::i18n::en() {
        return match id {
            1 => "Head", 2 => "Neck", 3 => "Shoulders", 4 => "Shirt", 5 => "Chest", 6 => "Waist", 7 => "Legs", 8 => "Feet",
            9 => "Wrists", 10 => "Hands", 11 => "Finger 1", 12 => "Finger 2", 13 => "Trinket 1", 14 => "Trinket 2",
            15 => "Back", 16 => "Main hand", 17 => "Off hand", 18 => "Ranged", 19 => "Tabard", _ => "?",
        };
    }
    match id {
        1 => "Kopf", 2 => "Hals", 3 => "Schultern", 4 => "Hemd", 5 => "Brust", 6 => "Taille", 7 => "Beine", 8 => "Füße",
        9 => "Handgelenke", 10 => "Hände", 11 => "Finger 1", 12 => "Finger 2", 13 => "Schmuck 1", 14 => "Schmuck 2",
        15 => "Rücken", 16 => "Waffenhand", 17 => "Schildhand", 18 => "Distanz", 19 => "Wappenrock", _ => "?",
    }
}

/// Werte-Schlüssel (neu sprachneutral, alt deutsch) -> (Reihenfolge, Beschriftung, Prozent?)
pub fn stat_label(key: &str) -> Option<(u8, &'static str, bool)> {
    let (o, de, p) = stat_label_de(key)?;
    if !crate::i18n::en() { return Some((o, de, p)); }
    const EN: [&str; 17] = ["Strength", "Agility", "Stamina", "Intellect", "Spirit", "Armor", "Health", "Mana", "Attack power", "Crit (melee)",
        "Crit (spell)", "Shadow damage", "Fire damage", "Healing", "Dodge", "Parry", "Block"];
    Some((o, EN[o as usize], p))
}

fn stat_label_de(key: &str) -> Option<(u8, &'static str, bool)> {
    Some(match key {
        "str" | "Staerke" => (0, "Stärke", false), "agi" | "Beweglichkeit" => (1, "Beweglichkeit", false),
        "sta" | "Ausdauer" => (2, "Ausdauer", false), "int" | "Intelligenz" => (3, "Intelligenz", false),
        "spi" | "Willenskraft" => (4, "Willenskraft", false), "armor" | "ruestung" => (5, "Rüstung", false),
        "health" | "lebenMax" => (6, "Gesundheit", false), "mana" | "manaMax" => (7, "Mana", false),
        "ap" | "angriffskraft" => (8, "Angriffskraft", false), "crit" | "krit" => (9, "Kritisch (Nahkampf)", true),
        "spellCrit" | "zauberKrit" => (10, "Kritisch (Zauber)", true), "spellShadow" | "zauberSchadenSchatten" => (11, "Schattenschaden", false),
        "spellFire" | "zauberSchadenFeuer" => (12, "Feuerschaden", false), "healing" | "heilBonus" => (13, "Heilung", false),
        "dodge" | "ausweichen" => (14, "Ausweichen", true), "parry" | "parieren" => (15, "Parieren", true), "block" | "blocken" => (16, "Blocken", true),
        _ => return None,
    })
}

/// Bereiche, die das alte Addon (ClaudeSnapshot) gesammelt hat und die nur bei bestimmten Fenstern neu kommen:
/// fehlen sie in Grollo.lua noch, werden sie aus ClaudeSnapshot.lua übernommen
const CARRY_OVER: [&str; 11] = ["trainers", "recipes", "look", "questPOI", "sessions", "pets", "activePet", "bank", "bankUpdated", "xpMaxByLevel", "position"];

impl SnapData {
    pub fn load(file: &Path) -> Option<SnapData> {
        let mtime = file.metadata().and_then(|m| m.modified()).ok()?;
        let src = std::fs::read_to_string(file).ok()?;
        let mut all = lua::parse_file(&src);
        let mut db = all.remove(crate::profile::ADDON_VAR).or_else(|| all.remove(crate::profile::LEGACY_VAR))?;
        if db.get("character").is_nil() { return None; } // halb geschriebene Datei
        // Umstieg vom alten Addon: gesammelte Daten, die Grollo erst nach und nach selbst erfasst, mitnehmen
        let legacy = file.with_file_name(format!("{}.lua", crate::profile::LEGACY_ADDON));
        if legacy != file && legacy.is_file() {
            if let (Some(old), Lv::T(t)) = (std::fs::read_to_string(&legacy).ok().and_then(|s| lua::parse_file(&s).remove(crate::profile::LEGACY_VAR)), &mut db) {
                for k in CARRY_OVER {
                    if !t.map.contains_key(k) { if let Lv::T(o) = &old { if let Some(v) = o.map.get(k) { t.map.insert(k.to_string(), v.clone()); } } }
                }
            }
        }
        let mut sd = SnapData { file: file.to_path_buf(), mtime, db, xp_rate: None };
        sd.xp_rate = sd.calc_xp_rate();
        Some(sd)
    }

    /// Maximalstufe in WoW Forever
    pub const MAX_LEVEL: i64 = 60;
    pub fn at_max(&self) -> bool { self.level() >= Self::MAX_LEVEL }

    /// EP, die für eine Stufe nötig waren (das Addon merkt sie sich je Stufe)
    pub fn xp_max_at(&self, l: i64) -> Option<f64> {
        let m = self.db.get("xpMaxByLevel");
        let v = m.get(&l.to_string());
        if !v.is_nil() { return Some(v.n()); }
        let a = m.idx((l - 1).max(0) as usize);
        (!a.is_nil()).then(|| a.n())
    }

    /// EP-Gewinn einer Sitzung über Stufengrenzen: Rest der Startstufe + volle Zwischenstufen + EP der Endstufe
    pub fn session_xp(&self, x: &Lv) -> Option<f64> {
        let (l0, l1, x0, x1) = (x.get("level0").i(), x.get("level").i(), x.get("xp0").n(), x.get("xp").n());
        if l0 == 0 || l1 == 0 { return None; }
        if l1 == l0 { return Some((x1 - x0).max(0.0)); }
        let mut sum = self.xp_max_at(l0)? - x0;
        for l in l0 + 1..l1 { sum += self.xp_max_at(l)?; }
        Some(sum + x1)
    }

    /// EP pro Stunde: die jüngsten Sitzungen (mind. 10 Min.) bis zusammen etwa 3 Stunden
    fn calc_xp_rate(&self) -> Option<f64> {
        if self.at_max() { return None; }
        let (mut xp, mut hrs) = (0.0, 0.0);
        for x in self.db.get("sessions").arr().iter().rev() {
            let h = (x.get("stop").n() - x.get("start").n()) / 3600.0;
            if h < 10.0 / 60.0 { continue; }
            let Some(g) = self.session_xp(x) else { continue };
            xp += g; hrs += h;
            if hrs >= 3.0 { break; }
        }
        (hrs >= 0.25 && xp > 0.0).then(|| xp / hrs)
    }
    pub fn changed_on_disk(&self) -> bool { self.file.metadata().and_then(|m| m.modified()).map(|m| m != self.mtime).unwrap_or(false) }

    pub fn ch(&self) -> &Lv { self.db.get("character") }
    pub fn name(&self) -> String { self.ch().get("name").text() }
    pub fn level(&self) -> i64 { self.ch().get("level").i() }

    pub fn equip(&self) -> Vec<Equip> {
        self.db.get("equipment").arr().iter().filter(|e| !e.get("empty").b() && e.get("id").i() > 0)
            .map(|e| Equip { slot: e.get("slotId").i() as u32, item: e.get("id").i() as u32, inv_type: e.get("equipLoc").text() }).collect()
    }
    pub fn bag_items(&self) -> Vec<&Lv> { self.db.get("bags").arr().iter().flat_map(|b| b.get("items").arr().iter()).collect() }
    pub fn bank_items(&self) -> Vec<&Lv> { self.db.get("bank").arr().iter().flat_map(|b| b.get("items").arr().iter()).collect() }
    pub fn count_item(&self, name: &str) -> i64 { self.bag_items().iter().filter(|i| i.get("name").s() == name).map(|i| i.get("count").i().max(1)).sum() }
    pub fn count_item_id(&self, id: i64) -> i64 { self.bag_items().iter().filter(|i| i.get("id").i() == id).map(|i| i.get("count").i().max(1)).sum() }
    pub fn is_warlock(&self) -> bool { self.ch().get("classToken").s() == "WARLOCK" }
    /// Seelensplitter in den Taschen (nur Hexenmeister, sonst 0)
    pub fn soul_shards(&self) -> i64 { if self.is_warlock() { self.count_item_id(SOUL_SHARD).max(self.count_item("Seelensplitter")).max(self.count_item("Soul Shard")) } else { 0 } }
    pub fn bag_free(&self) -> (i64, i64) {
        let bags = self.db.get("bags").arr();
        (bags.iter().map(|b| b.get("free").i()).sum(), bags.iter().map(|b| b.get("slots").i()).sum())
    }

    /// Hinweise für Übersicht und Funk, als (Kennung, Text). Die Kennung bestimmt Etikett und Farbe in der Oberfläche.
    pub fn hints(&self) -> Vec<(&'static str, String)> {
        let mut h = vec![];
        let empty: Vec<String> = self.db.get("equipment").arr().iter()
            .filter(|e| e.get("empty").b() && !COSMETIC_SLOTS.contains(&e.get("slotId").i()))
            .map(|e| slot_name(e.get("slotId").i()).to_string()).collect();
        if !empty.is_empty() { h.push(("LEER", tf!("Leere Plätze: {}", "Empty slots: {}", empty.join(", ")))); }
        let low: Vec<String> = self.db.get("equipment").arr().iter().filter_map(|e| {
            let d = e.get("durability").s();
            let (a, b) = d.split_once('/')?;
            let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
            (b > 0.0 && a / b < 0.5).then(|| format!("{} ({d})", e.get("name").s()))
        }).collect();
        if !low.is_empty() { h.push(("REPARIER", tf!("Reparieren: {}", "Repair: {}", low.join(", ")))); }
        let done: Vec<String> = self.db.get("quests").arr().iter().filter(|q| q.get("complete").b()).map(|q| q.get("title").text()).collect();
        if !done.is_empty() { h.push(("ABGEBEN", tf!("{} {} fertig zum Abgeben: {}", "{} {} ready to turn in: {}", done.len(), match (done.len() == 1, crate::i18n::en()) { (true, false) => "Quest", (false, false) => "Quests", (true, true) => "quest", (false, true) => "quests" }, done.join(", ")))); }
        let (free, slots) = self.bag_free();
        if slots > 0 && free < 6 { h.push(("TASCHEN", tf!("Taschen fast voll: nur noch {free} von {slots} Plätzen frei", "Bags almost full: only {free} of {slots} slots free"))); }
        let shards = self.soul_shards();
        if self.is_warlock() && shards < 3 { h.push(("SPLITTER", tf!("Nur {shards} Seelensplitter: Seelendieb auf sterbende Gegner wirken", "Only {shards} soul shards: cast Drain Soul on dying enemies"))); }
        // veraltete Ränge in den Aktionsleisten
        let best = |name: &str| -> i64 { self.db.get("spells").arr().iter().filter(|s| s.get("name").s() == name).map(|s| rank_num(s.get("rank").s())).max().unwrap_or(0) };
        let mut old = vec![];
        for a in self.db.get("actionbars").arr() {
            let (name, rank) = if a.get("type").s() == "macro" { (a.get("macroSpell").s(), a.get("macroRank").s()) } else { (a.get("name").s(), a.get("rank").s()) };
            let (r, b) = (rank_num(rank), best(name));
            if r > 0 && b > r && !old.iter().any(|o: &String| o.starts_with(name)) { old.push(tf!("{name} (Rang {r} → {b})", "{name} (rank {r} → {b})")); }
        }
        if !old.is_empty() { h.push(("LEISTEN", tf!("Veraltete Ränge auf der Leiste: {}", "Outdated ranks on your bars: {}", old.join(", ")))); }
        let (xp, max) = (self.ch().get("xp").n(), self.ch().get("xpMax").n());
        if let Some(rate) = self.xp_rate { if max > xp { let hrs = (max - xp) / rate; h.push(("LEVEL", tf!("Stufe {} in etwa {} h {:02} min ({:.0} EP pro Stunde)", "Level {} in about {} h {:02} min ({:.0} XP per hour)", self.level() + 1, hrs as i64, ((hrs.fract()) * 60.0) as i64, rate))); } }
        // Stufe 60: Onyxia-Zugang (Drachenfeuer-Amulett, Item 16309) fehlt noch
        if self.at_max() && !self.db.get("keys").is_nil() && self.db.get("keys").get("16309").i() == 0 {
            h.push(("ONYXIA", t!("Onyxia-Zugang fehlt: Drachenfeuer-Amulett über die Questreihe holen (Tab Endgame)", "Onyxia attunement missing: get the Drakefire Amulet via the quest chain (Endgame tab)").to_string()));
        }
        // nächster Talentpunkt laut Plan (Tab NÄCHSTES)
        if let Some(t) = crate::guide::talent_queue(self).steps.first() {
            let when = if t.level <= self.level() { t!("jetzt verteilbar", "available now").to_string() } else { tf!("ab Stufe {}", "from level {}", t.level) };
            h.push(("TALENT", tf!("Nächster Punkt: {} {}/{} ({when}){}", "Next point: {} {}/{} ({when}){}", t.name, t.rank, t.max, if t.blocked { t!(", noch gesperrt", ", still locked") } else { "" })));
        }
        h
    }
}

pub fn rank_num(s: &str) -> i64 { s.split_whitespace().last().and_then(|x| x.parse().ok()).unwrap_or(0) }
pub fn money(c: i64) -> String { format!("{}g {:02}s {:02}c", c / 10000, (c / 100) % 100, c % 100) }

/// Ergebnis pro Snapshot-Stand merken: die UI zeichnet jedes Bild neu, rechnen muss man nur,
/// wenn sich die Datei geändert hat (oder `extra` – z. B. ein Zeitfenster – wechselt).
pub fn memo<T: Clone>(slot: &std::sync::Mutex<Option<(String, T)>>, s: &SnapData, extra: &str, f: impl FnOnce() -> T) -> T {
    let key = format!("{:?}|{:?}|{extra}|{}", s.file, s.mtime, crate::i18n::code());
    let mut g = slot.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((k, v)) = g.as_ref() { if *k == key { return v.clone(); } }
    let v = f();
    *g = Some((key, v.clone()));
    v
}

/// Kurzüberblick über einen Char (für die Übersicht aller Chars)
#[derive(Clone, Debug)]
pub struct CharSummary { pub name: String, pub realm: String, pub level: i64, pub class: String, pub class_token: String, pub gold: i64, pub updated: String, pub zone: String }

/// Kurzüberblick für mehrere Addon-Dateien; liest eine Datei nur neu, wenn sie sich geändert hat
pub fn summaries(files: &[PathBuf]) -> Vec<CharSummary> {
    use std::collections::HashMap;
    static CACHE: std::sync::Mutex<Option<HashMap<PathBuf, (SystemTime, Option<CharSummary>)>>> = std::sync::Mutex::new(None);
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = g.get_or_insert_with(HashMap::new);
    let mut out = vec![];
    for f in files {
        let Ok(mt) = f.metadata().and_then(|m| m.modified()) else { continue };
        let fresh = cache.get(f).is_some_and(|(t, _)| *t == mt);
        if !fresh {
            let sum = std::fs::read_to_string(f).ok().and_then(|src| {
                let mut all = lua::parse_file(&src);
                let db = all.remove(crate::profile::ADDON_VAR).or_else(|| all.remove(crate::profile::LEGACY_VAR))?;
                let ch = db.get("character");
                if ch.is_nil() { return None; }
                Some(CharSummary { name: ch.get("name").s().into(), realm: ch.get("realm").s().into(), level: ch.get("level").i(), class: ch.get("class").s().into(),
                    class_token: ch.get("classToken").s().into(), gold: ch.get("moneyCopper").i(), updated: db.get("updated").s().into(), zone: ch.get("zone").s().into() })
            });
            cache.insert(f.clone(), (mt, sum));
        }
        if let Some((_, Some(s))) = cache.get(f) { out.push(s.clone()); }
    }
    out
}
