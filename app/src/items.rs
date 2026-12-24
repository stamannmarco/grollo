//! Item-Bewertung (ist das Teil aus der Tasche besser als meins?) und Taschen-Aufräumen.
//! Werte kommen aus der WoW-Schnittstelle und den Tooltip-Zeilen des Addons, Gewichte aus data\statweights.json
//! (je Klasse und Talentbaum).
use crate::lua::Lv;
use crate::snapdata::SnapData;
use serde_json::Value;
use std::collections::HashMap;

pub type Stats = HashMap<&'static str, f64>;

fn num(s: &str) -> Option<f64> { s.trim().trim_end_matches(['%', '.', ',']).replace(',', ".").parse().ok() }

// Waffen-Unterklassen (classID 2, sprachunabhängig)
const W_BOW: i64 = 2; const W_GUN: i64 = 3; const W_THROWN: i64 = 16; const W_XBOW: i64 = 18; const W_WAND: i64 = 19;
fn is_weapon(it: &Lv) -> bool { it.get("classID").i() == 2 }
fn is_wand(it: &Lv) -> bool { (is_weapon(it) && it.get("subclassID").i() == W_WAND) || matches!(it.get("subtype").s(), "Zauberstäbe" | "Wands") }
fn is_ranged_weapon(it: &Lv) -> bool {
    (is_weapon(it) && matches!(it.get("subclassID").i(), W_BOW | W_GUN | W_THROWN | W_XBOW))
        || matches!(it.get("equipLoc").s(), "INVTYPE_RANGED" | "INVTYPE_THROWN") || (it.get("equipLoc").s() == "INVTYPE_RANGEDRIGHT" && !is_wand(it))
}
fn dps_key(it: &Lv) -> &'static str { if is_wand(it) { "wand_dps" } else if is_ranged_weapon(it) { "ranged_dps" } else { "weapon_dps" } }

/// Werte-Schlüssel aus der WoW-Schnittstelle (GetItemStats). Widerstände zählen beim Leveln nicht.
fn api_key(k: &str, it: &Lv) -> &'static [&'static str] {
    match k {
        "ITEM_MOD_STRENGTH_SHORT" => &["str"], "ITEM_MOD_AGILITY_SHORT" => &["agi"], "ITEM_MOD_STAMINA_SHORT" => &["sta"],
        "ITEM_MOD_INTELLECT_SHORT" => &["int"], "ITEM_MOD_SPIRIT_SHORT" => &["spi"], "RESISTANCE0_NAME" => &["armor"],
        "ITEM_MOD_ATTACK_POWER_SHORT" => &["ap"], "ITEM_MOD_RANGED_ATTACK_POWER_SHORT" => &["rap"],
        "ITEM_MOD_FERAL_ATTACK_POWER_SHORT" | "ITEM_MOD_FERAL_ATTACK_POWER" => &["feral_ap"],
        // "Schaden und Heilung um bis zu X" kommt als SPELL_POWER: zählt für beides
        "ITEM_MOD_SPELL_POWER_SHORT" => &["sp", "heal"],
        "ITEM_MOD_SPELL_DAMAGE_DONE_SHORT" => &["sp"], "ITEM_MOD_SPELL_HEALING_DONE_SHORT" => &["heal"],
        "ITEM_MOD_SHADOW_DAMAGE_DONE_SHORT" => &["sp_shadow"], "ITEM_MOD_FIRE_DAMAGE_DONE_SHORT" => &["sp_fire"],
        "ITEM_MOD_FROST_DAMAGE_DONE_SHORT" => &["sp_frost"], "ITEM_MOD_ARCANE_DAMAGE_DONE_SHORT" => &["sp_arcane"],
        "ITEM_MOD_NATURE_DAMAGE_DONE_SHORT" => &["sp_nature"], "ITEM_MOD_HOLY_DAMAGE_DONE_SHORT" => &["sp_holy"],
        "ITEM_MOD_MANA_REGENERATION_SHORT" | "ITEM_MOD_POWER_REGEN0_SHORT" => &["mp5"],
        "ITEM_MOD_HEALTH_REGENERATION_SHORT" | "ITEM_MOD_HEALTH_REGEN_SHORT" => &["hp5"],
        "ITEM_MOD_CRIT_RATING_SHORT" | "ITEM_MOD_CRIT_MELEE_RATING_SHORT" | "ITEM_MOD_CRIT_RANGED_RATING_SHORT" => &["crit"],
        "ITEM_MOD_CRIT_SPELL_RATING_SHORT" => &["spell_crit"],
        "ITEM_MOD_HIT_RATING_SHORT" | "ITEM_MOD_HIT_MELEE_RATING_SHORT" | "ITEM_MOD_HIT_RANGED_RATING_SHORT" => &["hit"],
        "ITEM_MOD_HIT_SPELL_RATING_SHORT" => &["spell_hit"],
        "ITEM_MOD_DEFENSE_SKILL_RATING_SHORT" => &["defense"], "ITEM_MOD_DODGE_RATING_SHORT" => &["dodge"],
        "ITEM_MOD_PARRY_RATING_SHORT" => &["parry"], "ITEM_MOD_BLOCK_RATING_SHORT" => &["block"], "ITEM_MOD_BLOCK_VALUE_SHORT" => &["block_value"],
        "ITEM_MOD_SPELL_PENETRATION_SHORT" => &["spell_pen"],
        "ITEM_MOD_DAMAGE_PER_SECOND_SHORT" => match dps_key(it) { "wand_dps" => &["wand_dps"], "ranged_dps" => &["ranged_dps"], _ => &["weapon_dps"] },
        _ => &[],
    }
}

/// Werte eines Items: WoW-Schnittstelle (sprachunabhängig) und Tooltip-Zeilen (deutsch oder englisch).
/// Je Wert zählt der größere der beiden Funde, damit nichts doppelt und nichts verloren geht
/// (die Schnittstelle kennt nicht jeden Anlege-Effekt, der Tooltip nicht jede Schreibweise).
pub fn stats(it: &Lv) -> Stats {
    let mut st = base_stats(it);
    for (k, v) in enchant_stats(it) { *st.entry(k).or_insert(0.0) += v; }
    st
}

/// Text der Verzauberung aus dem Tooltip ("Zaubermacht +4 und Rüstung +24"), leer ohne
pub fn enchant_text(it: &Lv) -> String {
    it.get("tooltip").arr().iter().find_map(|l| l.s().strip_prefix("Verzaubert: ").or_else(|| l.s().strip_prefix("Enchanted: "))).unwrap_or("").trim().to_string()
}
/// Werte der Verzauberung: "Intelligenz +3", "+10 Ausdauer", auch mehrere mit "und", "and" oder "/"
pub fn enchant_stats(it: &Lv) -> Stats {
    let mut st: Stats = HashMap::new();
    let txt = enchant_text(it);
    for part in txt.replace(" und ", "/").replace(" and ", "/").replace(", ", "/").split('/') {
        let p = part.trim();
        let Some(i) = p.find('+') else { continue };
        let n: String = p[i + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(v) = n.parse::<f64>() else { continue };
        let name = format!("{}{}", &p[..i], &p[i + 1 + n.len()..]).trim().to_lowercase();
        let keys: &[&'static str] = match name.as_str() {
            "stärke" | "strength" => &["str"], "beweglichkeit" | "agility" => &["agi"], "ausdauer" | "stamina" => &["sta"],
            "intelligenz" | "intellect" => &["int"], "willenskraft" | "spirit" => &["spi"], "rüstung" | "armor" => &["armor"],
            "zaubermacht" | "spell power" | "heilung" | "zauberschaden" => &["sp", "heal"], "angriffskraft" | "attack power" => &["ap"],
            "schattenschaden" | "shadow damage" => &["sp_shadow"], "feuerschaden" | "fire damage" => &["sp_fire"], "frostschaden" | "frost damage" => &["sp_frost"],
            "heilzauber" | "healing spells" => &["heal"], "verteidigung" | "defense" => &["defense"], "alle werte" | "all stats" => &["str", "agi", "sta", "int", "spi"],
            _ => &[],
        };
        for k in keys { *st.entry(k).or_insert(0.0) += v; }
    }
    st
}

/// Werte des Teils ohne Verzauberung
pub fn base_stats(it: &Lv) -> Stats {
    let mut st: Stats = HashMap::new();
    for (k, v) in it.get("stats").entries() {
        for key in api_key(k, it) { let e = st.entry(key).or_insert(0.0); *e = e.max(v.n()); }
    }
    for (k, v) in tooltip_stats(it) { let e = st.entry(k).or_insert(0.0); *e = e.max(v); }
    st
}

/// Zahl hinter "um bis zu" / "um" / "by up to" / "by" (erste passende Stelle ab `from`)
fn number_after(p: &str, from: usize) -> Option<f64> {
    let rest = &p[from..];
    for sep in ["um bis zu ", "by up to ", "um ", "by "] {
        if let Some(i) = rest.find(sep) {
            let tail = &rest[i + sep.len()..];
            let n: String = tail.chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
            if let Some(v) = num(&n) { return Some(v); }
        }
    }
    None
}
fn has(p: &str, words: &[&str]) -> bool { words.iter().any(|w| p.contains(w)) }

/// Anlege-Effekt auswerten ("Anlegen: …" / "Equip: …"); eine Zeile kann zwei Werte haben
/// ("… Heilung um bis zu 11 und den verursachten Schaden um bis zu 4.")
fn equip_line(p: &str, st: &mut Stats) {
    let lp = p.to_lowercase();
    let mut add = |k: &'static str, v: f64| { let e = st.entry(k).or_insert(0.0); *e = e.max(v); };
    // Mana / Gesundheit alle 5 Sek.
    if has(&lp, &["alle 5 sek", "per 5 sec", "every 5 sec"]) {
        let n: Option<f64> = lp.split(|c: char| !(c.is_ascii_digit() || c == ',')).filter(|x| !x.is_empty() && *x != "5").find_map(num);
        if let Some(v) = n { if has(&lp, &["mana"]) { add("mp5", v) } else if has(&lp, &["gesundheit", "health"]) { add("hp5", v) } }
        return;
    }
    // Heilung und Schaden getrennt in einer Zeile
    let heal_at = lp.find("heilung um").or_else(|| lp.find("healing done").or_else(|| lp.find("healing by")));
    let dmg_at = lp.find("schaden um").or_else(|| lp.find("damage done by").or_else(|| lp.find("damage by")));
    let both = has(&lp, &["schaden und heilung", "damage and healing", "heilung und schaden"]);
    let school = if has(&lp, &["schattenzauber", "shadow spells", "schattenschaden"]) { Some("sp_shadow") }
        else if has(&lp, &["feuerzauber", "fire spells", "feuerschaden"]) { Some("sp_fire") }
        else if has(&lp, &["frostzauber", "frost spells", "frostschaden"]) { Some("sp_frost") }
        else if has(&lp, &["arkanzauber", "arcane spells", "arkanschaden"]) { Some("sp_arcane") }
        else if has(&lp, &["naturzauber", "nature spells", "naturschaden"]) { Some("sp_nature") }
        else if has(&lp, &["heiligzauber", "holy spells", "heiligschaden"]) { Some("sp_holy") } else { None };
    let magic = has(&lp, &["zauber", "spells", "magische", "magical"]);
    if magic && (heal_at.is_some() || dmg_at.is_some() || both) && !has(&lp, &["kritisch", "critical", "treffer", "hit"]) {
        if both { if let Some(v) = number_after(&lp, 0) { add("sp", v); add("heal", v); } return; }
        if let Some(i) = heal_at { if let Some(v) = number_after(&lp, i) { add("heal", v); } }
        if let Some(i) = dmg_at { if let Some(v) = number_after(&lp, i) { add(school.unwrap_or("sp"), v); } }
        return;
    }
    let v = match number_after(&lp, 0) { Some(v) => v, None => return };
    if has(&lp, &["distanzangriffskraft", "ranged attack power"]) { add("rap", v) }
    else if has(&lp, &["angriffskraft", "attack power"]) { if has(&lp, &["katzen", "bären", "cat", "bear"]) { add("feral_ap", v) } else { add("ap", v) } }
    else if has(&lp, &["kritisch", "critical"]) { if magic { add("spell_crit", v) } else { add("crit", v) } }
    else if has(&lp, &["trefferchance", "chance to hit", "hit with"]) { if magic { add("spell_hit", v) } else { add("hit", v) } }
    else if has(&lp, &["verteidigung", "defense"]) { add("defense", v) }
    else if has(&lp, &["ausweichen", "dodge"]) { add("dodge", v) }
    else if has(&lp, &["parieren", "parry"]) { add("parry", v) }
    else if has(&lp, &["blockwert", "block value", "blocks"]) && !has(&lp, &["chance"]) { add("block_value", v) }
    else if has(&lp, &["blocken", "block"]) { add("block", v) }
}

fn tooltip_stats(it: &Lv) -> Stats {
    let mut st: Stats = HashMap::new();
    for line in it.get("tooltip").arr() {
        for part in line.s().split("  |  ") {
            let p = part.trim();
            // "+7 Intelligenz" / "+7 Intellect" (Widerstände zählen nicht)
            if let Some(rest) = p.strip_prefix('+') {
                if let Some((n, name)) = rest.split_once(' ') {
                    let key = match name.trim() {
                        "Intelligenz" | "Intellect" => "int", "Willenskraft" | "Spirit" => "spi", "Ausdauer" | "Stamina" => "sta",
                        "Stärke" | "Strength" => "str", "Beweglichkeit" | "Agility" => "agi", "Angriffskraft" | "Attack Power" => "ap", _ => "" };
                    if let (false, Some(v)) = (key.is_empty(), num(n)) { let e = st.entry(key).or_insert(0.0); *e = e.max(v); }
                }
            }
            if let Some(rest) = p.strip_prefix("Anlegen:").or_else(|| p.strip_prefix("Equip:")) { equip_line(rest.trim(), &mut st); }
            // "(25,8 Schaden pro Sekunde)" / "(25.8 damage per second)"
            if let Some(x) = p.strip_prefix('(').and_then(|x| x.strip_suffix(" Schaden pro Sekunde)").or_else(|| x.strip_suffix(" damage per second)"))) {
                if let Some(v) = num(x) { st.insert(dps_key(it), v); }
            }
            // "37 Rüstung" / "37 Armor", Schild: "12 Blocken" / "12 Block"
            if let Some(x) = p.strip_suffix(" Rüstung").or_else(|| p.strip_suffix(" Armor")) { if let Some(v) = num(x) { st.insert("armor", v); } }
            if let Some(x) = p.strip_suffix(" Blocken").or_else(|| p.strip_suffix(" Block")) { if let Some(v) = num(x) { st.insert("block_value", v); } }
        }
    }
    st
}

/// Anzeigename eines Werts (für die Begründung im Tab Inventar)
pub fn stat_label(k: &str) -> &'static str {
    let en = crate::i18n::en();
    match (k, en) {
        ("str", false) => "Stärke", ("str", true) => "Strength", ("agi", false) => "Beweglichkeit", ("agi", true) => "Agility",
        ("sta", false) => "Ausdauer", ("sta", true) => "Stamina", ("int", false) => "Intelligenz", ("int", true) => "Intellect",
        ("spi", false) => "Willenskraft", ("spi", true) => "Spirit", ("armor", false) => "Rüstung", ("armor", true) => "Armor",
        ("ap", false) => "Angriffskraft", ("ap", true) => "Attack power", ("rap", false) => "Distanzangriffskraft", ("rap", true) => "Ranged AP",
        ("feral_ap", false) => "Angriffskraft (Gestalt)", ("feral_ap", true) => "Feral AP",
        ("sp", false) => "Zauberschaden", ("sp", true) => "Spell damage", ("heal", false) => "Heilung", ("heal", true) => "Healing",
        ("sp_shadow", false) => "Schattenschaden", ("sp_shadow", true) => "Shadow damage", ("sp_fire", false) => "Feuerschaden", ("sp_fire", true) => "Fire damage",
        ("sp_frost", false) => "Frostschaden", ("sp_frost", true) => "Frost damage", ("sp_arcane", false) => "Arkanschaden", ("sp_arcane", true) => "Arcane damage",
        ("sp_nature", false) => "Naturschaden", ("sp_nature", true) => "Nature damage", ("sp_holy", false) => "Heiligschaden", ("sp_holy", true) => "Holy damage",
        ("mp5", false) => "Mana/5 Sek.", ("mp5", true) => "Mana/5 sec", ("hp5", false) => "Gesundheit/5 Sek.", ("hp5", true) => "Health/5 sec",
        ("crit", false) => "% Krit", ("crit", true) => "% crit", ("spell_crit", false) => "% Zauberkrit", ("spell_crit", true) => "% spell crit",
        ("hit", false) => "% Trefferchance", ("hit", true) => "% hit", ("spell_hit", false) => "% Zaubertreffer", ("spell_hit", true) => "% spell hit",
        ("defense", false) => "Verteidigung", ("defense", true) => "Defense", ("dodge", false) => "% Ausweichen", ("dodge", true) => "% dodge",
        ("parry", false) => "% Parieren", ("parry", true) => "% parry", ("block", false) => "% Blocken", ("block", true) => "% block",
        ("block_value", false) => "Blockwert", ("block_value", true) => "Block value", ("spell_pen", false) => "Zauberdurchschlag", ("spell_pen", true) => "Spell penetration",
        ("weapon_dps", false) => "Waffen-DPS", ("weapon_dps", true) => "Weapon DPS", ("ranged_dps", false) => "Fernkampf-DPS", ("ranged_dps", true) => "Ranged DPS",
        ("wand_dps", false) => "Zauberstab-DPS", ("wand_dps", true) => "Wand DPS",
        _ => "?",
    }
}
/// "+9 Intelligenz, +4 Zauberschaden" (nur Werte, die für die Klasse zählen, wichtigste zuerst)
pub fn explain(st: &Stats, w: &HashMap<String, f64>) -> String {
    let mut v: Vec<(&str, f64, f64)> = st.iter().filter_map(|(k, x)| { let g = w.get(*k).copied().unwrap_or(0.0); (g > 0.0 && *x > 0.0).then_some((*k, *x, x * g)) }).collect();
    v.sort_by(|a, b| b.2.total_cmp(&a.2));
    let txt: Vec<String> = v.iter().map(|(k, x, _)| {
        let n = if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x:.1}") };
        if stat_label(k).starts_with('%') { format!("+{n}{}", stat_label(k)) } else { format!("+{n} {}", stat_label(k)) }
    }).collect();
    if txt.is_empty() { crate::t!("nichts Passendes", "nothing useful").to_string() } else { txt.join(", ") }
}

static WEIGHTS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
fn weights_file() -> &'static Value {
    WEIGHTS.get_or_init(|| std::fs::read_to_string(crate::profile::data_dir().join("statweights.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null))
}
fn obj_weights(o: &Value) -> HashMap<String, f64> {
    o["w"].as_object().or(o.as_object()).map(|m| m.iter().filter_map(|(k, v)| v.as_f64().map(|f| (k.clone(), f))).collect()).unwrap_or_default()
}
/// Punkte je Talentbaum (Baum 1–3 von links nach rechts, wie im Spiel)
pub fn tree_points(s: &SnapData) -> [i64; 3] {
    let nodes: Vec<&Lv> = s.db.path("talents.traits.trees").arr().iter().flat_map(|t| t.get("nodes").arr()).collect();
    let mut xs: Vec<i64> = nodes.iter().map(|n| n.get("posX").i()).collect(); xs.sort(); xs.dedup();
    let mut bases = vec![]; for (i, &x) in xs.iter().enumerate() { if i == 0 || x - xs[i - 1] > 1200 { bases.push(x); } }
    let mut pts = [0i64; 3];
    for n in &nodes {
        if let Some(t) = bases.iter().rposition(|&b| n.get("posX").i() >= b) { if t < 3 { pts[t] += n.get("activeRank").i(); } }
    }
    pts
}
/// Gewichte, Notiz und Spezialisierung für eine Klasse. Die Spezialisierung ist der Talentbaum mit den meisten Punkten
/// (ohne Punkte: die als "default" markierte). Altes Dateiformat (Gewichte direkt unter der Klasse) geht weiter.
pub fn weights_for(class: &str, pts: [i64; 3]) -> (HashMap<String, f64>, String) {
    let c = &weights_file()["classes"][class];
    let Some(specs) = c["specs"].as_array() else { return (obj_weights(c), c["note"].as_str().unwrap_or("").to_string()) };
    let best = (0..3).max_by_key(|&i| (pts[i], -(i as i64))).filter(|&i| pts[i] > 0).map(|i| i as i64 + 1);
    let spec = best.and_then(|t| specs.iter().find(|x| x["tree"].as_i64() == Some(t)))
        .or_else(|| specs.iter().find(|x| x["default"].as_bool() == Some(true))).or(specs.first());
    match spec {
        Some(x) => {
            let (n, t) = if crate::i18n::en() { ("name_en", "note_en") } else { ("name", "note") };
            (obj_weights(x), format!("{}: {}", x[n].as_str().or(x["name"].as_str()).unwrap_or("?"), x[t].as_str().or(x["note"].as_str()).unwrap_or("")))
        }
        None => (HashMap::new(), String::new()),
    }
}
pub fn weights(s: &SnapData) -> (HashMap<String, f64>, String) { weights_for(s.ch().get("classToken").s(), tree_points(s)) }
pub fn score(st: &Stats, w: &HashMap<String, f64>) -> f64 { st.iter().map(|(k, v)| v * w.get(*k).copied().unwrap_or(0.0)).sum() }

/// Kann der Char das tragen? Zuerst, was WoW selbst sagt (rote Tooltip-Zeilen außer der Stufe, ab Addon 0.10.5),
/// sonst die Regeln aus dem Original: Rüstungsart, Kette erst ab 40 (Jäger, Schamane), Platte erst ab 40 (Krieger, Paladin),
/// Waffenarten je Klasse, Schilde, Nebenhand-Waffen nur mit Beidhändigkeit, Relikte je Klasse.
pub fn can_wear(class: &str, level: i64, it: &Lv) -> bool {
    let red = it.get("red").arr();
    if !red.is_empty() && red.iter().any(|l| { let t = l.s(); !(t.starts_with("Benötigt Stufe") || t.starts_with("Requires Level")) }) { return false; }
    if !it.get("red").is_nil() { return true; } // WoW hat nichts rot markiert (außer evtl. der Stufe)
    let (cid, sub) = (it.get("classID").i(), it.get("subclassID").i());
    if it.get("classID").is_nil() {
        // alte Daten ohne IDs: nur Rüstungsart prüfen
        if it.get("type").s() != "Rüstung" && it.get("type").s() != "Armor" { return true; }
        let sub = match it.get("subtype").s() { "Leather" | "Leder" => 2, "Mail" | "Kette" => 3, "Plate" | "Platte" => 4, _ => 1 };
        return armor_ok(sub, class, level);
    }
    if cid == 2 && it.get("equipLoc").s() == "INVTYPE_WEAPONOFFHAND" && !dual_wield(class, level) { return false; }
    can_wear_ids(class, level, cid, sub)
}
/// Dasselbe nur über Klassen-IDs des Gegenstands (für Items aus den Spieldaten)
pub fn can_wear_ids(class: &str, level: i64, cid: i64, sub: i64) -> bool {
    match cid { 4 => armor_ok(sub, class, level), 2 => weapon_ok(sub, class), _ => true }
}
fn armor_ok(sub: i64, class: &str, level: i64) -> bool {
    match sub {
        0 | 1 => true, // Verschiedenes (Schmuck, Ringe, Umhänge, Nebenhand-Gegenstände), Stoff
        2 => !matches!(class, "MAGE" | "PRIEST" | "WARLOCK"),
        3 => matches!(class, "WARRIOR" | "PALADIN") || (matches!(class, "HUNTER" | "SHAMAN") && level >= 40),
        4 => matches!(class, "WARRIOR" | "PALADIN") && level >= 40,
        6 => matches!(class, "WARRIOR" | "PALADIN" | "SHAMAN"),
        7 => class == "PALADIN", 8 => class == "DRUID", 9 => class == "SHAMAN",
        _ => true,
    }
}
fn dual_wield(class: &str, level: i64) -> bool { class == "ROGUE" || (matches!(class, "WARRIOR" | "HUNTER") && level >= 20) }
fn weapon_ok(sub: i64, class: &str) -> bool {
    // 0 Axt 1H, 1 Axt 2H, 2 Bogen, 3 Schusswaffe, 4 Streitkolben 1H, 5 Streitkolben 2H, 6 Stangenwaffe, 7 Schwert 1H, 8 Schwert 2H,
    // 10 Stab, 13 Faust, 15 Dolch, 16 Wurfwaffe, 18 Armbrust, 19 Zauberstab, 20 Angel
    let ok: &[i64] = match class {
        "WARRIOR" => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 13, 15, 16, 18],
        "PALADIN" => &[0, 1, 4, 5, 6, 7, 8],
        "HUNTER" => &[0, 1, 2, 3, 6, 7, 8, 10, 13, 15, 16, 18],
        "ROGUE" => &[2, 3, 4, 7, 13, 15, 16, 18],
        "PRIEST" => &[4, 10, 15, 19],
        "SHAMAN" => &[0, 1, 4, 5, 10, 13, 15],
        "MAGE" | "WARLOCK" => &[7, 10, 15, 19],
        "DRUID" => &[4, 5, 10, 13, 15],
        _ => return true,
    };
    sub == 20 || ok.contains(&sub)
}
fn is_trade_good(it: &Lv) -> bool { it.get("classID").i() == 7 || matches!(it.get("type").s(), "Handwerkswaren" | "Trade Goods" | "Tradeskill") }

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
pub struct Upgrade { pub id: i64, pub loc: String, pub name: String, pub quality: i64, pub vs: String, pub new: f64, pub old: f64, pub level_ok: bool, pub where_: &'static str, pub why_new: String, pub why_old: String }

/// Items aus Taschen/Bank, die laut Gewichtung besser sind als das Angelegte
pub fn upgrades(s: &SnapData) -> Vec<Upgrade> {
    static M: std::sync::Mutex<Option<(String, Vec<Upgrade>)>> = std::sync::Mutex::new(None);
    crate::snapdata::memo(&M, s, "", || upgrades_calc(s))
}
fn upgrades_calc(s: &SnapData) -> Vec<Upgrade> {
    let class = s.ch().get("classToken").s();
    let (w, _) = weights(s);
    upgrades_with(s.db.get("equipment").arr(), s.bag_items(), s.bank_items(), class, s.level(), &w)
}
pub fn upgrades_with(equipment: &[Lv], bags: Vec<&Lv>, bank: Vec<&Lv>, class: &str, level: i64, w: &HashMap<String, f64>) -> Vec<Upgrade> {
    if w.is_empty() { return vec![]; }
    let eq: Vec<&Lv> = equipment.iter().filter(|e| !e.get("empty").b()).collect();
    let eq_score = |e: &Lv| score(&stats(e), w);
    let none = crate::t!("leer", "empty").to_string();
    let mut out = vec![];
    for (where_, list) in [(crate::t!("Tasche", "bags"), bags), (crate::t!("Bank", "bank"), bank)] {
        for it in list {
            let loc = it.get("equipLoc").s();
            let g = slot_group(loc);
            if g.is_empty() || !can_wear(class, level, it) { continue; }
            let st_new = stats(it);
            let new = score(&st_new, w);
            if new <= 0.0 { continue; }
            // Gegenstück: bei Ring/Schmuck das schwächere, bei Zweihand Haupt- + Nebenhand
            let same: Vec<&&Lv> = eq.iter().filter(|e| slot_group(e.get("equipLoc").s()) == g).collect();
            let (old, vs, why_old) = if loc == "INVTYPE_2HWEAPON" || loc == "INVTYPE_STAFF" {
                let offs: Vec<&&Lv> = eq.iter().filter(|e| slot_group(e.get("equipLoc").s()) == "off").collect();
                let off: f64 = offs.iter().map(|e| eq_score(e)).sum();
                let main = same.first().map(|e| eq_score(e)).unwrap_or(0.0);
                let mut st_old = same.first().map(|e| stats(e)).unwrap_or_default();
                for o in &offs { for (k, v) in stats(o) { *st_old.entry(k).or_insert(0.0) += v; } }
                (main + off, same.first().map(|e| e.get("name").text()).unwrap_or_else(|| none.clone()) + if off > 0.0 { crate::t!(" + Nebenhand", " + off-hand") } else { "" }, explain(&st_old, w))
            } else {
                match same.iter().min_by(|a, b| eq_score(a).total_cmp(&eq_score(b))) {
                    Some(e) => (eq_score(e), e.get("name").text(), explain(&stats(e), w)),
                    None => (0.0, none.clone(), String::new()),
                }
            };
            if new > old * 1.02 + 0.5 {
                out.push(Upgrade { id: it.get("id").i(), loc: loc.to_string(), name: it.get("name").text(), quality: it.get("quality").i(), vs, new, old,
                    level_ok: it.get("minLevel").i() <= level, where_, why_new: explain(&st_new, w), why_old });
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

#[cfg(test)]
mod tests {
    use super::*;
    fn item(src: &str) -> Lv { crate::lua::parse_file(&format!("X = {src}")).remove("X").unwrap() }
    fn spec_w(class: &str, tree: usize) -> HashMap<String, f64> {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/statweights.json")).unwrap()).unwrap();
        let sp = v["classes"][class]["specs"].as_array().unwrap().iter().find(|x| x["tree"].as_i64() == Some(tree as i64)).unwrap().clone();
        obj_weights(&sp)
    }
    // Umhang mit Int, Heilung 11 / Schaden 4, Mana alle 5 Sek. (so wie im Spiel gespeichert)
    const CLOAK: &str = r#"{ ["name"] = "Umhang", ["equipLoc"] = "INVTYPE_CLOAK", ["classID"] = 4, ["subclassID"] = 1,
        ["stats"] = { ["ITEM_MOD_MANA_REGENERATION_SHORT"] = 4, ["ITEM_MOD_SPELL_HEALING_DONE_SHORT"] = 11, ["ITEM_MOD_SPELL_DAMAGE_DONE_SHORT"] = 4, ["ITEM_MOD_INTELLECT_SHORT"] = 9, ["RESISTANCE0_NAME"] = 29 },
        ["tooltip"] = { "Rücken", "29 Rüstung", "+9 Intelligenz", "Anlegen: Erhöht durch sämtliche Zauber und magische Effekte verursachte Heilung um bis zu 11 und den verursachten Schaden um bis zu 4.", "Anlegen: Stellt alle 5 Sek. 4 Mana wieder her." } }"#;
    const BLANKET: &str = r#"{ ["name"] = "Medizindecke", ["equipLoc"] = "INVTYPE_CLOAK", ["classID"] = 4, ["subclassID"] = 1, ["minLevel"] = 0,
        ["stats"] = { ["ITEM_MOD_SPIRIT_SHORT"] = 9, ["ITEM_MOD_STAMINA_SHORT"] = 4, ["RESISTANCE0_NAME"] = 30 },
        ["tooltip"] = { "Rücken", "30 Rüstung", "+4 Ausdauer", "+9 Willenskraft" } }"#;

    #[test]
    fn verzauberung_zaehlt_mit() {
        let r = item(r#"{ ["stats"] = { ["ITEM_MOD_INTELLECT_SHORT"] = 17 }, ["tooltip"] = { "+17 Intelligenz", "Verzaubert: Zaubermacht +4 und Rüstung +24" } }"#);
        assert_eq!((stats(&r).get("sp"), stats(&r).get("armor"), stats(&r).get("int")), (Some(&4.0), Some(&24.0), Some(&17.0)));
        assert_eq!(base_stats(&r).get("sp"), None);
        let e = item(r#"{ ["tooltip"] = { "Enchanted: +10 Stamina" } }"#);
        assert_eq!(stats(&e).get("sta"), Some(&10.0));
    }
    #[test]
    fn cloak_with_spell_damage_stays() {
        let (c, b) = (item(CLOAK), item(BLANKET));
        let st = stats(&c);
        assert_eq!(st.get("sp"), Some(&4.0)); assert_eq!(st.get("heal"), Some(&11.0)); assert_eq!(st.get("mp5"), Some(&4.0)); assert_eq!(st.get("int"), Some(&9.0));
        // nur aus dem Tooltip (ohne Schnittstelle) muss dasselbe herauskommen
        let t = tooltip_stats(&c);
        assert_eq!((t.get("sp"), t.get("heal"), t.get("mp5"), t.get("int")), (Some(&4.0), Some(&11.0), Some(&4.0), Some(&9.0)));
        for tree in 1..=3 {
            let w = spec_w("WARLOCK", tree);
            let ups = upgrades_with(std::slice::from_ref(&c), vec![&b], vec![], "WARLOCK", 41, &w);
            assert!(ups.is_empty(), "Baum {tree}: Medizindecke darf nicht besser sein ({:.1} gegen {:.1})", score(&stats(&b), &w), score(&st, &w));
        }
    }
    #[test]
    fn tooltip_variants() {
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Anlegen: Erhöht durch Zauber und magische Effekte zugefügten Schaden und Heilung um bis zu 7." } }"#));
        assert_eq!((t.get("sp"), t.get("heal")), (Some(&7.0), Some(&7.0)));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Anlegen: Erhöht den durch Schattenzauber und -effekte verursachten Schaden um bis zu 13." } }"#));
        assert_eq!(t.get("sp_shadow"), Some(&13.0));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Equip: Increases damage and healing done by magical spells and effects by up to 12." } }"#));
        assert_eq!((t.get("sp"), t.get("heal")), (Some(&12.0), Some(&12.0)));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Anlegen: Erhöht Eure Chance, einen kritischen Treffer mit Zaubern zu erzielen, um 1%." } }"#));
        assert_eq!(t.get("spell_crit"), Some(&1.0));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Anlegen: Erhöht Eure Chance, einen kritischen Treffer zu erzielen, um 1%." } }"#));
        assert_eq!(t.get("crit"), Some(&1.0));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Anlegen: +24 Angriffskraft." } }"#));
        assert!(t.get("ap").is_none() || t.get("ap") == Some(&24.0));
        let t = tooltip_stats(&item(r#"{ ["tooltip"] = { "Equip: Restores 3 mana per 5 sec." } }"#));
        assert_eq!(t.get("mp5"), Some(&3.0));
    }
    #[test]
    fn who_can_wear_what() {
        let mace = item(r#"{ ["classID"] = 2, ["subclassID"] = 4, ["equipLoc"] = "INVTYPE_WEAPON" }"#);
        assert!(!can_wear("WARLOCK", 41, &mace)); assert!(can_wear("PRIEST", 41, &mace)); assert!(can_wear("SHAMAN", 10, &mace));
        let mail = item(r#"{ ["classID"] = 4, ["subclassID"] = 3, ["equipLoc"] = "INVTYPE_CHEST" }"#);
        assert!(!can_wear("HUNTER", 39, &mail)); assert!(can_wear("HUNTER", 40, &mail)); assert!(can_wear("WARRIOR", 10, &mail)); assert!(!can_wear("ROGUE", 60, &mail));
        let plate = item(r#"{ ["classID"] = 4, ["subclassID"] = 4, ["equipLoc"] = "INVTYPE_CHEST" }"#);
        assert!(!can_wear("PALADIN", 39, &plate)); assert!(can_wear("PALADIN", 40, &plate));
        let shield = item(r#"{ ["classID"] = 4, ["subclassID"] = 6, ["equipLoc"] = "INVTYPE_SHIELD" }"#);
        assert!(can_wear("SHAMAN", 20, &shield)); assert!(!can_wear("DRUID", 20, &shield));
        let offhand = item(r#"{ ["classID"] = 2, ["subclassID"] = 15, ["equipLoc"] = "INVTYPE_WEAPONOFFHAND" }"#);
        assert!(can_wear("ROGUE", 10, &offhand)); assert!(!can_wear("WARRIOR", 19, &offhand)); assert!(can_wear("WARRIOR", 20, &offhand)); assert!(!can_wear("MAGE", 40, &offhand));
        // WoW markiert rot: zählt vor den eigenen Regeln; die Stufe allein ist kein Grund
        let red = item(r#"{ ["classID"] = 2, ["subclassID"] = 7, ["equipLoc"] = "INVTYPE_WEAPON", ["red"] = { "Einhandschwerter" } }"#);
        assert!(!can_wear("WARLOCK", 41, &red));
        let lvl = item(r#"{ ["classID"] = 2, ["subclassID"] = 4, ["equipLoc"] = "INVTYPE_WEAPON", ["red"] = { "Benötigt Stufe 44" } }"#);
        assert!(can_wear("WARLOCK", 41, &lvl), "rote Stufe ist kein Klassenverbot, WoW hat sonst nichts rot markiert");
    }
    #[test]
    fn all_weights_valid() {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/statweights.json")).unwrap()).unwrap();
        let known = ["str","agi","sta","int","spi","armor","ap","rap","feral_ap","sp","heal","sp_shadow","sp_fire","sp_frost","sp_arcane","sp_nature","sp_holy","mp5","hp5","crit","hit","spell_crit","spell_hit","defense","dodge","parry","block","block_value","spell_pen","weapon_dps","ranged_dps","wand_dps"];
        for class in ["WARRIOR","PALADIN","HUNTER","ROGUE","PRIEST","SHAMAN","MAGE","WARLOCK","DRUID"] {
            let specs = v["classes"][class]["specs"].as_array().unwrap_or_else(|| panic!("{class}"));
            assert_eq!(specs.len(), 3, "{class}");
            assert_eq!(specs.iter().filter(|x| x["default"].as_bool() == Some(true)).count(), 1, "{class}: genau ein default");
            for sp in specs { for k in sp["w"].as_object().unwrap().keys() { assert!(known.contains(&k.as_str()), "{class}: unbekannter Schlüssel {k}"); } }
        }
    }
    /// Mit echten Spieldaten: GROLLO_TEST_SNAP=pfad/Grollo.lua cargo test real_snapshot_gear -- --nocapture
    #[test]
    fn real_snapshot_gear() {
        let Ok(p) = std::env::var("GROLLO_TEST_SNAP") else { return };
        let s = SnapData::load(std::path::Path::new(&p)).expect("Datei");
        let class = s.ch().get("classToken").s().to_string();
        let pts = tree_points(&s);
        let v: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/statweights.json")).unwrap()).unwrap();
        let best = (0..3).max_by_key(|&i| (pts[i], -(i as i64))).filter(|&i| pts[i] > 0).map(|i| i + 1).unwrap_or(1);
        let w = obj_weights(v["classes"][class.as_str()]["specs"].as_array().unwrap().iter().find(|x| x["tree"].as_i64() == Some(best as i64)).unwrap());
        println!("{class} Stufe {} Bäume {pts:?} -> Baum {best}", s.level());
        for e in s.db.get("equipment").arr().iter().filter(|e| !e.get("empty").b()) {
            println!("  an: {:28} {:6.1}  {}", e.get("name").text(), score(&stats(e), &w), explain(&stats(e), &w));
        }
        let ups = upgrades_with(s.db.get("equipment").arr(), s.bag_items(), s.bank_items(), &class, s.level(), &w);
        for u in &ups { println!("  UPGRADE {} statt {}: {:.1} ({}) gegen {:.1} ({})", u.name, u.vs, u.new, u.why_new, u.old, u.why_old); }
        // unbekannte Schnittstellen-Werte melden (außer Widerständen)
        for it in s.bag_items().into_iter().chain(s.db.get("equipment").arr().iter()) {
            for (k, _) in it.get("stats").entries() {
                if api_key(k, it).is_empty() && !k.contains("RESISTANCE") { println!("  nicht zugeordnet: {k} ({})", it.get("name").text()); }
            }
        }
        assert!(!ups.iter().any(|u| u.name == "Medizindecke"), "Medizindecke als Upgrade");
    }
}
