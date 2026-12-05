//! Item-Bewertung (ist das Teil aus der Tasche besser als meins?) und Taschen-Aufräumen.
//! Werte kommen aus den Tooltip-Zeilen des Addons, Gewichte aus data\statweights.json.
use crate::lua::Lv;
use crate::snapdata::SnapData;
use serde_json::Value;
use std::collections::HashMap;

pub type Stats = HashMap<&'static str, f64>;

fn num(s: &str) -> Option<f64> { s.trim().trim_end_matches('%').replace(',', ".").parse().ok() }

fn is_wand(it: &Lv) -> bool { (it.get("classID").i() == 2 && it.get("subclassID").i() == 19) || matches!(it.get("subtype").s(), "Zauberstäbe" | "Wands") }

/// Werte eines Items: zuerst aus der WoW-Schnittstelle (Addon v1.2, sprachunabhängig),
/// Anlege-Effekte (Zauberschaden usw.) aus den Tooltip-Zeilen (deutsch oder englisch)
pub fn stats(it: &Lv) -> Stats {
    let mut api: Stats = HashMap::new();
    for (k, v) in it.get("stats").entries() {
        let key = match k {
            "ITEM_MOD_INTELLECT_SHORT" => "int", "ITEM_MOD_SPIRIT_SHORT" => "spi", "ITEM_MOD_STAMINA_SHORT" => "sta",
            "ITEM_MOD_STRENGTH_SHORT" => "str", "ITEM_MOD_AGILITY_SHORT" => "agi", "ITEM_MOD_ATTACK_POWER_SHORT" => "ap",
            "ITEM_MOD_SPELL_POWER_SHORT" => "sp", "RESISTANCE0_NAME" => "armor",
            "ITEM_MOD_DAMAGE_PER_SECOND_SHORT" => if is_wand(it) { "wand_dps" } else { "weapon_dps" },
            _ => "",
        };
        if !key.is_empty() { *api.entry(key).or_insert(0.0) += v.n(); }
    }
    let tip = tooltip_stats(it);
    if api.is_empty() { return tip; }
    for (k, v) in tip { api.entry(k).or_insert(v); }
    api
}

fn tooltip_stats(it: &Lv) -> Stats {
    let mut st: Stats = HashMap::new();
    for line in it.get("tooltip").arr() {
        for part in line.s().split("  |  ") {
            let p = part.trim();
            // "+7 Intelligenz" / "+7 Intellect"
            if let Some(rest) = p.strip_prefix('+') {
                if let Some((n, name)) = rest.split_once(' ') {
                    let key = match name.trim() {
                        "Intelligenz" | "Intellect" => "int", "Willenskraft" | "Spirit" => "spi", "Ausdauer" | "Stamina" => "sta",
                        "Stärke" | "Strength" => "str", "Beweglichkeit" | "Agility" => "agi", "Angriffskraft" | "Attack Power" => "ap", _ => "" };
                    if let (false, Some(v)) = (key.is_empty(), num(n)) { *st.entry(key).or_insert(0.0) += v; }
                }
            }
            // "Anlegen: Erhöht … um bis zu 7." / "Equip: Increases … by up to 7."
            if p.starts_with("Anlegen:") || p.starts_with("Equip:") {
                let v = ["um bis zu ", "by up to ", "um ", "by "].iter().find_map(|sep| p.rsplit_once(sep).and_then(|(_, x)| num(x.trim_end_matches('.'))));
                if let Some(v) = v {
                    let key = if p.contains("Schattenzauber") || p.contains("Shadow spells") { "sp_shadow" }
                        else if p.contains("Feuerzauber") || p.contains("Fire spells") { "sp_fire" }
                        else if p.contains("Schaden und Heilung") || p.contains("Zauberschaden") || p.contains("damage and healing done by magical") { "sp" }
                        else if p.contains("Angriffskraft") || p.contains("Attack Power") { "ap" }
                        else if p.contains("kritische") || p.contains("critical strike") { "crit" } else { "" };
                    if !key.is_empty() { *st.entry(key).or_insert(0.0) += v; }
                }
            }
            // "(25,8 Schaden pro Sekunde)" / "(25.8 damage per second)"
            if let Some(x) = p.strip_prefix('(').and_then(|x| x.strip_suffix(" Schaden pro Sekunde)").or_else(|| x.strip_suffix(" damage per second)"))) {
                if let Some(v) = num(x) { st.insert(if is_wand(it) { "wand_dps" } else { "weapon_dps" }, v); }
            }
            // "37 Rüstung" / "37 Armor"
            if let Some(x) = p.strip_suffix(" Rüstung").or_else(|| p.strip_suffix(" Armor")) { if let Some(v) = num(x) { st.insert("armor", v); } }
        }
    }
    st
}

static WEIGHTS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
fn weights_file() -> &'static Value {
    WEIGHTS.get_or_init(|| std::fs::read_to_string(crate::profile::data_dir().join("statweights.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null))
}
/// Gewichte + Notiz für eine Klasse
pub fn weights(class: &str) -> (HashMap<String, f64>, String) {
    let c = &weights_file()["classes"][class];
    let w = c.as_object().map(|o| o.iter().filter_map(|(k, v)| v.as_f64().map(|f| (k.clone(), f))).collect()).unwrap_or_default();
    (w, c["note"].as_str().unwrap_or("").to_string())
}
pub fn score(st: &Stats, w: &HashMap<String, f64>) -> f64 { st.iter().map(|(k, v)| v * w.get(*k).copied().unwrap_or(0.0)).sum() }

/// Darf die Klasse diesen Rüstungstyp tragen? (Stoffträger nur Stoff, Platte nur Krieger/Paladin, Kette nicht für Schurke/Druide)
pub fn can_wear(class: &str, it: &Lv) -> bool {
    // ab Addon v1.2: classID 4 = Rüstung, subclassID 2 Leder, 3 Kette, 4 Platte (sprachunabhängig)
    if !it.get("classID").is_nil() {
        if it.get("classID").i() != 4 { return true; }
        let sub = match it.get("subclassID").i() { 2 => "Leder", 3 => "Kette", 4 => "Platte", _ => "" };
        return wear_ok(sub, class);
    }
    if it.get("type").s() != "Rüstung" && it.get("type").s() != "Armor" { return true; }
    let sub = match it.get("subtype").s() { "Leather" => "Leder", "Mail" => "Kette", "Plate" => "Platte", x => x };
    wear_ok(sub, class)
}
fn is_trade_good(it: &Lv) -> bool { it.get("classID").i() == 7 || matches!(it.get("type").s(), "Handwerkswaren" | "Trade Goods" | "Tradeskill") }
fn wear_ok(sub: &str, class: &str) -> bool {
    match (sub, class) {
        ("Leder" | "Kette" | "Platte", "MAGE" | "PRIEST" | "WARLOCK") => false,
        ("Platte", c) => matches!(c, "WARRIOR" | "PALADIN"),
        ("Kette", "ROGUE" | "DRUID") => false,
        _ => true,
    }
}

/// Plätze, mit denen ein Item verglichen wird (equipLoc -> Gruppe)
fn slot_group(loc: &str) -> &'static str {
    match loc {
        "INVTYPE_CHEST" | "INVTYPE_ROBE" => "chest",
        "INVTYPE_WEAPON" | "INVTYPE_WEAPONMAINHAND" | "INVTYPE_2HWEAPON" | "INVTYPE_STAFF" => "main",
        "INVTYPE_HOLDABLE" | "INVTYPE_WEAPONOFFHAND" | "INVTYPE_SHIELD" => "off",
        "INVTYPE_RANGED" | "INVTYPE_RANGEDRIGHT" | "INVTYPE_THROWN" | "INVTYPE_RELIC" => "ranged",
        "INVTYPE_FINGER" => "finger", "INVTYPE_TRINKET" => "trinket",
        "INVTYPE_HEAD" => "head", "INVTYPE_NECK" => "neck", "INVTYPE_SHOULDER" => "shoulder", "INVTYPE_CLOAK" => "back",
        "INVTYPE_WAIST" => "waist", "INVTYPE_LEGS" => "legs", "INVTYPE_FEET" => "feet", "INVTYPE_WRIST" => "wrist", "INVTYPE_HAND" => "hand",
        _ => "",
    }
}

#[derive(Clone)]
pub struct Upgrade { pub id: i64, pub loc: String, pub name: String, pub quality: i64, pub vs: String, pub new: f64, pub old: f64, pub level_ok: bool, pub where_: &'static str }

/// Items aus Taschen/Bank, die laut Gewichtung besser sind als das Angelegte
pub fn upgrades(s: &SnapData) -> Vec<Upgrade> {
    static M: std::sync::Mutex<Option<(String, Vec<Upgrade>)>> = std::sync::Mutex::new(None);
    crate::snapdata::memo(&M, s, "", || upgrades_calc(s))
}
fn upgrades_calc(s: &SnapData) -> Vec<Upgrade> {
    let class = s.ch().get("classToken").s();
    let (w, _) = weights(class);
    if w.is_empty() { return vec![]; }
    let eq: Vec<&Lv> = s.db.get("equipment").arr().iter().filter(|e| !e.get("empty").b()).collect();
    let eq_score = |e: &Lv| score(&stats(e), &w);
    let mut out = vec![];
    for (where_, list) in [("Tasche", s.bag_items()), ("Bank", s.bank_items())] {
        for it in list {
            let loc = it.get("equipLoc").s();
            let g = slot_group(loc);
            if g.is_empty() || !can_wear(class, it) { continue; }
            let new = score(&stats(it), &w);
            if new <= 0.0 { continue; }
            // Gegenstück: bei Ring/Schmuck das schwächere, bei Zweihand Haupt- + Nebenhand
            let same: Vec<&&Lv> = eq.iter().filter(|e| slot_group(e.get("equipLoc").s()) == g).collect();
            let (old, vs) = if loc == "INVTYPE_2HWEAPON" || loc == "INVTYPE_STAFF" {
                let off: f64 = eq.iter().filter(|e| slot_group(e.get("equipLoc").s()) == "off").map(|e| eq_score(e)).sum();
                let main = same.first().map(|e| eq_score(e)).unwrap_or(0.0);
                (main + off, same.first().map(|e| e.get("name").text()).unwrap_or_else(|| "leer".into()) + if off > 0.0 { " + Nebenhand" } else { "" })
            } else {
                match same.iter().min_by(|a, b| eq_score(a).total_cmp(&eq_score(b))) {
                    Some(e) => (eq_score(e), e.get("name").text()),
                    None => (0.0, "leer".into()),
                }
            };
            if new > old * 1.02 + 0.5 {
                out.push(Upgrade { id: it.get("id").i(), loc: loc.to_string(), name: it.get("name").text(), quality: it.get("quality").i(), vs, new, old, level_ok: it.get("minLevel").i() <= s.level(), where_ });
            }
        }
    }
    out.sort_by(|a, b| (b.new - b.old).total_cmp(&(a.new - a.old)));
    out
}

#[derive(Clone)]
pub struct Cleanup { pub junk: Vec<(String, i64, i64)>, pub junk_total: i64, pub unused_mats: Vec<(String, i64)>, pub needed_mats: Vec<(String, i64, i64)> }

/// Grauer Kram (verkaufen), Handwerkswaren ohne Verwendung, Material, das gerade gebraucht wird
pub fn cleanup(s: &SnapData) -> Cleanup {
    static M: std::sync::Mutex<Option<(String, Cleanup)>> = std::sync::Mutex::new(None);
    crate::snapdata::memo(&M, s, "", || cleanup_calc(s))
}
fn cleanup_calc(s: &SnapData) -> Cleanup {
    let mut junk: HashMap<String, (i64, i64)> = HashMap::new();
    for it in s.bag_items() {
        if it.get("quality").i() == 0 && it.get("sellPriceCopper").i() > 0 {
            let e = junk.entry(it.get("name").text()).or_insert((0, 0));
            let c = it.get("count").i().max(1);
            e.0 += c; e.1 += c * it.get("sellPriceCopper").i();
        }
    }
    let mut junk: Vec<(String, i64, i64)> = junk.into_iter().map(|(k, v)| (k, v.0, v.1)).collect();
    junk.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    let junk_total = junk.iter().map(|j| j.2).sum();
    // alle Reagenzien aus bekannten Rezepten + Einkaufsliste
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_, p) in s.db.get("recipes").entries() { for r in p.get("recipes").arr() { for g in r.get("reagents").arr() { used.insert(g.get("name").text()); } } }
    let mut needed: HashMap<String, i64> = HashMap::new();
    for sk in s.db.get("skills").arr() {
        if let Some(p) = crate::guide::shopping_plan(s, sk.get("name").s(), sk.get("rank").i(), sk.get("max").i()) { for (n, q) in p.need { *needed.entry(n).or_insert(0) += q; } }
    }
    let have = crate::guide::have_counts(s);
    let mut unused: HashMap<String, i64> = HashMap::new();
    for it in s.bag_items() {
        if is_trade_good(it) && !used.contains(it.get("name").s()) && !needed.contains_key(it.get("name").s()) {
            *unused.entry(it.get("name").text()).or_insert(0) += it.get("count").i().max(1);
        }
    }
    let mut unused: Vec<(String, i64)> = unused.into_iter().collect(); unused.sort();
    let mut needed_mats: Vec<(String, i64, i64)> = needed.into_iter().map(|(n, q)| { let h = have.get(&n).copied().unwrap_or(0); (n, h, q) }).collect();
    needed_mats.sort_by(|a, b| (b.2 - b.1).cmp(&(a.2 - a.1)).then_with(|| a.0.cmp(&b.0)));
    Cleanup { junk, junk_total, unused_mats: unused, needed_mats }
}
