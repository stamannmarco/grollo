//! Addon-Daten (Grollo.lua, dazu ForeverXPbar und ForeverDungeonJournal, falls vorhanden) für die Oberfläche: Zugriff + Hinweise.
use crate::character::Equip;
use crate::lua::{self, Lv};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use crate::{t, tf};

pub struct SnapData {
    pub file: PathBuf,
    pub mtime: SystemTime,
    pub db: Lv,
    /// ForeverXPbar: EP pro Stunde (falls vorhanden)
    pub xp_rate: Option<f64>,
    /// ForeverXPbar (ForeverXPBarCharDB) und ForeverDungeonJournal (…CharacterDB), falls vorhanden
    pub xp: Lv,
    pub fdj: Lv,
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
        let read_sv = |addon: &str, var: &str| -> Lv {
            std::fs::read_to_string(file.with_file_name(format!("{addon}.lua"))).ok()
                .and_then(|s| lua::parse_file(&s).remove(var)).unwrap_or(Lv::Nil)
        };
        let xp = read_sv("ForeverXPbar", "ForeverXPBarCharDB");
        let fdj = read_sv("ForeverDungeonJournal", "ForeverDungeonJournalCharacterDB");
        // ForeverXPBarCharDB.chars["<Name>-<Realm>"].rate – mehrere Einträge möglich, der mit passender Stufe und längster Messung zählt
        let (name, level) = (db.path("character.name").s().to_string(), db.path("character.level").i());
        let xp_rate = xp.get("chars").entries().into_iter().filter(|(k, v)| k.starts_with(&name) && v.get("level").i() == level && v.get("rate").n() > 0.0)
            .max_by(|a, b| a.1.get("secs").n().total_cmp(&b.1.get("secs").n())).map(|(_, v)| v.get("rate").n());
        Some(SnapData { file: file.to_path_buf(), mtime, db, xp_rate, xp, fdj })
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
