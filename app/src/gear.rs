//! Tab „Ausrüstung“: Was sollte ich tauschen, wonach im Auktionshaus suchen, welche Verzauberung drauf?
//! Verzauberungen, Material und Wertebudgets kommen aus den Spieldaten des Nutzers, Angebote aus dem AH-Scan
//! des Addons, die Gewichtung aus data\statweights.json. Dadurch gilt alles für jede Klasse und Skillung.
use crate::casc::Casc;
use crate::db2::{self, Table};
use crate::items::{self, Stats};
use crate::lua::Lv;
use crate::snapdata::SnapData;
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

type Weights = HashMap<String, f64>;

#[derive(Clone, Debug)]
pub struct Mat { pub id: i64, pub name: String, pub count: i64, pub ilvl: i64, pub quality: i64 }
#[derive(Clone, Debug)]
pub struct Enchant {
    pub name: String, pub stats: Stats, class: i64, inv: i64, sub: i64, min_ilvl: i64,
    /// Rüstungsset o. ä.: das kauft man als Gegenstand (ID, Name, nötige Stufe)
    pub kit: Option<(i64, String, i64)>,
    pub mats: Vec<Mat>,
}
#[derive(Clone, Debug)]
pub struct DbItem { pub id: i64, pub name: String, pub quality: i64, pub ilvl: i64, pub level: i64, inv: i64, classes: i64, class_id: i64, sub_id: i64, pub stats: Stats }
pub struct GearDb { pub enchants: Vec<Enchant>, pub items: Vec<DbItem>, budget: HashMap<i64, Vec<f32>> }

/// Werte-ID der Spieldaten -> Schlüssel der Gewichtung. Prozentwerte (Treffer, Krit) stehen dort als Punkte
/// ohne sichere Umrechnung und bleiben deshalb weg.
fn stat_key(id: i64) -> Option<&'static str> {
    Some(match id { 3 => "agi", 4 => "str", 5 => "int", 6 => "spi", 7 => "sta", 38 => "ap", 39 => "rap", 41 => "heal", 42 => "sp", 43 => "mp5", 45 => "sp", 88 => "sp_shadow", _ => return None })
}
/// Budgetspalte in RandPropPoints je Platz (InventoryType)
fn budget_col(inv: i64) -> Option<usize> {
    Some(match inv { 1 | 5 | 20 | 7 | 17 => 0, 3 | 6 | 8 | 10 | 12 => 1, 2 | 9 | 11 | 16 | 14 | 23 => 2, 13 | 21 | 22 => 3, 15 | 25 | 26 => 4, _ => return None })
}
/// Rolle von Ausrüstungsplatz (slotId) zu InventoryType
fn slot_inv(slot: i64) -> i64 {
    match slot { 1 => 1, 2 => 2, 3 => 3, 5 => 5, 6 => 6, 7 => 7, 8 => 8, 9 => 9, 10 => 10, 11 | 12 => 11, 13 | 14 => 12, 15 => 16, 16 => 21, 17 => 23, 18 => 26, _ => 0 }
}
fn slot_of(loc: &str) -> &'static [i64] {
    match loc {
        "INVTYPE_HEAD" => &[1], "INVTYPE_NECK" => &[2], "INVTYPE_SHOULDER" => &[3], "INVTYPE_CHEST" | "INVTYPE_ROBE" => &[5], "INVTYPE_WAIST" => &[6],
        "INVTYPE_LEGS" => &[7], "INVTYPE_FEET" => &[8], "INVTYPE_WRIST" => &[9], "INVTYPE_HAND" => &[10], "INVTYPE_FINGER" => &[11, 12], "INVTYPE_TRINKET" => &[13, 14],
        "INVTYPE_CLOAK" => &[15], "INVTYPE_WEAPON" | "INVTYPE_WEAPONMAINHAND" | "INVTYPE_2HWEAPON" | "INVTYPE_STAFF" => &[16],
        "INVTYPE_HOLDABLE" | "INVTYPE_WEAPONOFFHAND" | "INVTYPE_SHIELD" => &[17],
        "INVTYPE_RANGED" | "INVTYPE_RANGEDRIGHT" | "INVTYPE_THROWN" | "INVTYPE_RELIC" => &[18], _ => &[],
    }
}
fn class_bit(c: &str) -> i64 {
    match c { "WARRIOR" => 1, "PALADIN" => 2, "HUNTER" => 4, "ROGUE" => 8, "PRIEST" => 16, "SHAMAN" => 64, "MAGE" => 128, "WARLOCK" => 256, "DRUID" => 1024, _ => 0 }
}
fn add(st: &mut Stats, k: &'static str, v: f64) { if v > 0.0 { *st.entry(k).or_insert(0.0) += v; } }

/// Werte eines Zaubers, der beim Anlegen wirkt (Verzauberungen vom Typ „Anlegen: …“)
fn aura_stats(st: &mut Stats, aura: i64, v: f64, misc: i64) {
    match aura {
        13 if misc & 126 == 126 => add(st, "sp", v),
        13 => for (bit, k) in [(2, "sp_holy"), (4, "sp_fire"), (8, "sp_nature"), (16, "sp_frost"), (32, "sp_shadow"), (64, "sp_arcane")] { if misc & bit != 0 { add(st, k, v) } },
        135 => add(st, "heal", v),
        29 => match misc { 0 => add(st, "str", v), 1 => add(st, "agi", v), 2 => add(st, "sta", v), 3 => add(st, "int", v), 4 => add(st, "spi", v),
            -1 => for k in ["str", "agi", "sta", "int", "spi"] { add(st, k, v) }, _ => {} },
        22 if misc & 1 != 0 => add(st, "armor", v),
        99 => add(st, "ap", v), 124 => add(st, "rap", v), 85 if misc == 0 => add(st, "mp5", v),
        49 => add(st, "dodge", v), 47 => add(st, "parry", v), 51 => add(st, "block", v), 52 => add(st, "crit", v), 54 => add(st, "hit", v), 55 => add(st, "spell_hit", v), 57 => add(st, "spell_crit", v),
        34 => add(st, "sta", v / 10.0), _ => {}
    }
}

static DB: std::sync::OnceLock<GearDb> = std::sync::OnceLock::new();
/// Tabellen einmal beim Start laden. Klappt das nicht (z. B. nach einem Patch), fehlt nur dieser Tab.
pub fn init(c: &Casc, dbd: &Path) -> Result<()> { if DB.get().is_none() { let _ = DB.set(GearDb::load(c, dbd)?); } Ok(()) }
pub fn db() -> Option<&'static GearDb> { DB.get() }

impl GearDb {
    pub fn load(c: &Casc, dbd: &Path) -> Result<GearDb> {
        let get = |name: &str, fdid: u32| -> Result<Table> {
            let d = c.read(fdid).with_context(|| format!("{name} lesen"))?;
            db2::parse(name, &d, &std::fs::read_to_string(dbd.join(format!("{name}.dbd"))).with_context(|| format!("{name}.dbd fehlt"))?)
        };
        let sparse = get("ItemSparse", 1572924)?;
        let item = get("Item", 841626)?;
        let ench = get("SpellItemEnchantment", 1362771)?;
        let effects = get("SpellEffect", 1140088)?;
        let names = get("SpellName", 1990283)?;
        let search: HashSet<u32> = get("ItemSearchName", 1273408)?.ids.iter().copied().collect();
        let mut by_spell: HashMap<u32, Vec<usize>> = HashMap::new();
        for r in effects.iter() { by_spell.entry(r.u("SpellID")).or_default().push(r.i); }
        let eq: HashMap<u32, (i64, i64, i64)> = get("SpellEquippedItems", 1140011)?.iter().map(|r| (r.u("SpellID"), (r.i("EquippedItemClass"), r.i("EquippedItemInvTypes"), r.i("EquippedItemSubclass")))).collect();
        let reag: HashMap<u32, Vec<(i64, i64)>> = get("SpellReagents", 841946)?.iter().map(|r| (r.u("SpellID"), r.arr("Reagent").into_iter().zip(r.arr("ReagentCount")).filter(|x| x.0 > 0).collect())).collect();
        // Gegenstand -> Effekt -> Zauber
        let eff_spell: HashMap<u32, u32> = get("ItemEffect", 969941)?.iter().map(|r| (r.id(), r.u("SpellID"))).collect();
        let mut spell_items: HashMap<u32, Vec<u32>> = HashMap::new();
        for r in get("ItemXItemEffect", 3177687)?.iter() { if let Some(s) = eff_spell.get(&r.u("ItemEffectID")) { spell_items.entry(*s).or_default().push(r.u("ItemID")); } }
        let mat = |id: i64, count: i64| { let r = sparse.row(id as u32)?; Some(Mat { id, name: r.s("Display_lang").to_string(), count, ilvl: r.i("ItemLevel"), quality: r.i("OverallQualityID") }) };

        let mut enchants = vec![];
        for r in effects.iter().filter(|r| r.i("Effect") == 53) {
            let spell = r.u("SpellID");
            let (Some(e), Some(&(class, inv, sub))) = (ench.row(r.arr("EffectMiscValue").first().copied().unwrap_or(0) as u32), eq.get(&spell)) else { continue };
            let mats: Option<Vec<Mat>> = reag.get(&spell).map(|v| v.iter().filter_map(|&(i, n)| mat(i, n)).collect::<Vec<_>>()).filter(|v| !v.is_empty());
            // Ohne Material: nur, wenn es einen handelbaren Gegenstand dafür gibt (Rüstungssets). Seelengebundene Belohnungen fallen raus.
            let kit = if mats.is_some() { None } else {
                spell_items.get(&spell).into_iter().flatten().filter_map(|i| sparse.row(*i)).find(|r| r.i("Bonding") == 0 && !r.s("Display_lang").is_empty())
                    .map(|r| (r.id() as i64, r.s("Display_lang").to_string(), r.i("RequiredLevel")))
            };
            if mats.is_none() && kit.is_none() { continue; }
            let mut st = Stats::new();
            for ((t, v), a) in e.arr("Effect").into_iter().zip(e.arr("EffectPointsMin")).zip(e.arr("EffectArg")) {
                match t {
                    5 => if let Some(k) = stat_key(a) { add(&mut st, k, v as f64); if a == 45 { add(&mut st, "heal", v as f64) } },
                    4 if a == 0 => add(&mut st, "armor", v as f64),
                    // Waffenschaden: auf Schaden pro Sekunde umgerechnet mit typischem Tempo
                    2 => add(&mut st, "weapon_dps", v as f64 / if inv != 0 || sub & 0x1 != 0 { 2.4 } else { 3.3 }),
                    3 => for &i in by_spell.get(&(a as u32)).into_iter().flatten() {
                        let x = db2::Row { t: &effects, i };
                        aura_stats(&mut st, x.i("EffectAura"), x.f("EffectBasePointsF") as f64, x.arr("EffectMiscValue").first().copied().unwrap_or(0));
                    },
                    _ => {}
                }
            }
            if st.is_empty() { continue; }
            let name = kit.as_ref().map(|k| k.1.clone()).unwrap_or_else(|| names.row(spell).map(|n| n.s("Name_lang").to_string()).unwrap_or_default());
            enchants.push(Enchant { name, stats: st, class, inv, sub, min_ilvl: e.i("ItemLevelMin"), kit, mats: mats.unwrap_or_default() });
        }

        let budget: HashMap<i64, Vec<f32>> = get("RandPropPoints", 1310245)?.iter().flat_map(|r| [(2, "GoodF"), (3, "SuperiorF"), (4, "EpicF")].map(|(q, c)| (r.id() as i64 * 10 + q, r.farr(c)))).collect();
        // Handelbare Rüstung und Schmuck aus den lokalen Spieldaten (Waffen nicht: deren Zaubermacht steht dort nicht)
        let mut list = vec![];
        for r in sparse.iter().filter(|r| r.i("Bonding") == 2 && r.i("RequiredSkill") == 0 && search.contains(&r.id())) {
            let (inv, q, ilvl) = (r.i("InventoryType"), r.i("OverallQualityID"), r.i("ItemLevel"));
            let (Some(col), true) = (budget_col(inv), (2..=4).contains(&q) && !matches!(inv, 13 | 15 | 17 | 21 | 22 | 25 | 26)) else { continue };
            let Some(b) = budget.get(&(ilvl * 10 + q)).and_then(|v| v.get(col)) else { continue };
            let mut st = Stats::new();
            for (id, p) in r.arr("StatModifier_bonusStat").into_iter().zip(r.arr("StatPercentEditor")) {
                let v = (*b as f64 * p as f64 / 10000.0).round();
                if let Some(k) = stat_key(id) { add(&mut st, k, v); if id == 45 { add(&mut st, "heal", v) } }
            }
            let Some(it) = item.row(r.id()) else { continue };
            if !st.is_empty() {
                list.push(DbItem { id: r.id() as i64, name: r.s("Display_lang").to_string(), quality: q, ilvl, level: r.i("RequiredLevel"), inv, classes: r.i("AllowableClass"),
                    class_id: it.i("ClassID"), sub_id: it.i("SubclassID"), stats: st });
            }
        }
        Ok(GearDb { enchants, items: list, budget })
    }

    /// So viel Wertung ist auf dieser Stufe an diesem Platz mit einem passenden grünen Teil drin
    fn target(&self, level: i64, slot: i64, w: &Weights) -> Option<f64> {
        if !matches!(slot, 1..=12 | 15) { return None; }
        let b = *self.budget.get(&(level * 10 + 2))?.get(budget_col(slot_inv(slot))?)? as f64;
        let mut v: Vec<f64> = ["str", "agi", "int", "spi", "sta", "sp", "heal"].iter().filter_map(|k| w.get(*k).copied()).collect();
        v.sort_by(|a, b| b.total_cmp(a));
        Some(b * (0.65 * v.first()? + 0.35 * v.get(1).unwrap_or(&0.0)))
    }

    /// Beste sinnvolle Verzauberung für ein Teil. Unter Stufe 60 nur, was zur Stufe passt (kein Endgame-Material).
    fn best_enchant(&self, it: &Lv, slot: i64, level: i64, w: &Weights, have: f64) -> Option<(&Enchant, f64)> {
        let (cid, sub, ilvl) = (it.get("classID").i(), it.get("subclassID").i(), it.get("ilvl").i());
        let inv = match it.get("equipLoc").s() { "INVTYPE_ROBE" => 20, "INVTYPE_SHIELD" => 14, _ => slot_inv(slot) };
        self.enchants.iter().filter(|e| {
            e.class == cid && (e.sub == 0 || e.sub >> sub & 1 == 1) && (e.inv == 0 || e.inv >> inv & 1 == 1) && ilvl >= e.min_ilvl
                && (cid == 2 || e.inv != 0 || inv == 14)
                && e.kit.as_ref().is_none_or(|k| k.2 <= level)
                && (level >= SnapData::MAX_LEVEL || e.mats.iter().all(|m| m.ilvl <= level + 5 && m.quality < 4))
        }).map(|e| (e, items::score(&e.stats, w) - have)).filter(|x| x.1 >= 1.0)
            .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.mats.iter().map(|m| m.count).sum::<i64>().cmp(&a.0.mats.iter().map(|m| m.count).sum())))
    }
}

#[derive(Clone, Debug)]
pub struct Offer { pub id: i64, pub loc: String, pub name: String, pub quality: i64, pub level: i64, pub price: i64, pub gain: f64, pub why: String, pub affordable: bool }
#[derive(Clone, Debug)]
pub struct EnchTip { pub name: String, pub gain: f64, pub effect: String, pub kit: bool, pub mats: Vec<(String, i64, i64)>, pub cost: Option<i64> }
#[derive(Clone, Debug)]
pub struct Row { pub slot: i64, pub name: String, pub quality: i64, pub ilvl: i64, pub score: f64, pub pct: Option<i64>, pub enchanted: String, pub swap: bool, pub ench: Option<EnchTip>, pub offers: Vec<Offer>, pub search: Vec<Offer> }
#[derive(Clone, Debug)]
pub struct Plan { pub rows: Vec<Row>, pub scan_age: Option<i64>, pub note: String }

/// Plan für den Char, dringendste Plätze zuerst
pub fn plan(s: &SnapData, g: &GearDb) -> Plan {
    static M: std::sync::Mutex<Option<(String, Plan)>> = std::sync::Mutex::new(None);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    crate::snapdata::memo(&M, s, &(now / 60).to_string(), || {
        let (w, note) = items::weights(s);
        plan_with(s, g, &w, note, now)
    })
}
pub fn plan_with(s: &SnapData, g: &GearDb, w: &Weights, note: String, now: i64) -> Plan {
    let (class, level, gold) = (s.ch().get("classToken").s(), s.level(), s.ch().get("moneyCopper").i());
    let ah = s.db.get("ah");
    let price = |id: i64| { let p = ah.get("prices").get(&id.to_string()).i(); (p > 0).then_some(p) };
    let eq = s.db.get("equipment").arr();
    let at = |slot: i64| eq.iter().find(|e| e.get("slotId").i() == slot && !e.get("empty").b());
    let full = |slot: i64| at(slot).map(|e| items::score(&items::stats(e), w)).unwrap_or(0.0);
    let two_hand = at(16).is_some_and(|e| matches!(e.get("equipLoc").s(), "INVTYPE_2HWEAPON" | "INVTYPE_STAFF"));
    // Rüstung zählt für den Vergleich mit den Tabellen nicht mit, dort fehlt sie
    let no_armor = |st: &Stats| { let mut x = st.clone(); x.remove("armor"); items::score(&x, w) };

    let mut offers: HashMap<i64, Vec<Offer>> = HashMap::new();
    for it in ah.get("items").arr() {
        let loc = it.get("equipLoc").s();
        let slots = slot_of(loc);
        if slots.is_empty() || !items::can_wear(class, level, it) { continue; }
        // Ring und Schmuck: gegen das schwächere Teil. Zweihand: gegen beide Hände. Nebenhand nur ohne Zweihandwaffe.
        let slot = *slots.iter().min_by(|a, b| full(**a).total_cmp(&full(**b))).unwrap();
        if slot == 17 && two_hand { continue; }
        let old = if matches!(loc, "INVTYPE_2HWEAPON" | "INVTYPE_STAFF") { full(16) + full(17) } else { full(slot) };
        let st = items::stats(it);
        let gain = items::score(&st, w) - old;
        let p = it.get("buyout").i();
        if gain < 1.0 || p <= 0 { continue; }
        offers.entry(slot).or_default().push(Offer { id: it.get("id").i(), loc: loc.to_string(), name: it.get("name").text(), quality: it.get("quality").i(), level: it.get("minLevel").i(), price: p, gain,
            why: items::explain(&st, w), affordable: p <= gold && it.get("minLevel").i() <= level });
    }

    let mut rows = vec![];
    for slot in [1, 2, 3, 15, 5, 9, 10, 6, 7, 8, 11, 12, 13, 14, 16, 17, 18] {
        if slot == 17 && two_hand { continue; }
        let e = at(slot);
        let (base, ench_st) = e.map(|e| (items::base_stats(e), items::enchant_stats(e))).unwrap_or_default();
        let score = no_armor(&base).max(0.0);
        let target = g.target(level, slot, w);
        let pct = target.map(|t| (score / t * 100.0).round() as i64);
        let ilvl = e.map(|e| e.get("ilvl").i()).unwrap_or(0);
        let swap = match pct { Some(p) => p < 65, None => e.is_none() || (matches!(slot, 16..=18) && ilvl < level - 15) };
        let ench = e.and_then(|e| g.best_enchant(e, slot, level, w, items::score(&ench_st, w))).map(|(x, gain)| {
            let need: Vec<(i64, String, i64)> = match &x.kit { Some(k) => vec![(k.0, k.1.clone(), 1)], None => x.mats.iter().map(|m| (m.id, m.name.clone(), m.count)).collect() };
            let have = |id: i64| s.bag_items().into_iter().chain(s.bank_items()).filter(|i| i.get("id").i() == id).map(|i| i.get("count").i().max(1)).sum::<i64>();
            let cost = need.iter().map(|(id, _, n)| { let miss = (n - have(*id)).max(0); if miss == 0 { Some(0) } else { price(*id).map(|p| p * miss) } }).sum::<Option<i64>>();
            EnchTip { name: x.name.clone(), gain, effect: items::explain(&x.stats, w), kit: x.kit.is_some(), mats: need.into_iter().map(|(id, n, c)| (n, c, have(id))).collect(), cost }
        });
        let mut of = offers.remove(&slot).unwrap_or_default();
        // erst was du dir leisten kannst, dann der größte Gewinn
        of.sort_by(|a, b| b.affordable.cmp(&a.affordable).then(b.gain.total_cmp(&a.gain)).then(a.price.cmp(&b.price)));
        of.dedup_by(|a, b| a.id == b.id && a.name == b.name);
        // Suchvorschläge aus den Spieldaten (bei Ring und Schmuck nur beim schwächeren Platz)
        let weaker = match slot { 11 => full(11) <= full(12), 12 => full(12) < full(11), 13 | 14 => false, _ => true };
        let inv = slot_inv(slot);
        // nur Teile, die wirklich zur Skillung passen (sonst stünde beim Krieger ein Stoffteil mit etwas Ausdauer)
        let enough = |v: f64| match target { Some(t) => v >= t * 0.7, None => slot == 17 && w.get("sp").is_some_and(|x| *x >= 0.5) };
        let mut search: Vec<Offer> = if !weaker { vec![] } else {
            g.items.iter().filter(|i| (i.inv == inv || (inv == 5 && i.inv == 20) || (inv == 23 && i.inv == 14)) && i.level <= level && i.ilvl >= level - 15
                && (i.classes <= 0 || i.classes & class_bit(class) != 0) && items::can_wear_ids(class, level, i.class_id, i.sub_id) && enough(no_armor(&i.stats)))
                .map(|i| (i, no_armor(&i.stats) - score - items::score(&ench_st, w))).filter(|x| x.1 >= 1.0)
                .map(|(i, gain)| Offer { id: i.id, loc: String::new(), name: i.name.clone(), quality: i.quality, level: i.level, price: 0, gain, why: items::explain(&i.stats, w), affordable: true }).collect()
        };
        search.sort_by(|a, b| b.gain.total_cmp(&a.gain));
        of.truncate(4); search.truncate(5);
        rows.push(Row { slot, name: e.map(|e| e.get("name").text()).unwrap_or_default(), quality: e.map(|e| e.get("quality").i()).unwrap_or(0), ilvl, score, pct,
            enchanted: e.map(items::enchant_text).unwrap_or_default(), swap, ench, offers: of, search });
    }
    // dringend zuerst, davon wieder zuerst die Plätze, für die es einen Vorschlag gibt
    rows.sort_by_key(|r| (!r.swap, r.offers.is_empty() && r.search.is_empty(), r.pct.unwrap_or(100)));
    let t = ah.get("time").i();
    Plan { rows, scan_age: (t > 0).then(|| (now - t).max(0)), note }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Mit echten Daten: GROLLO_TEST_SNAP=Grollo.lua GROLLO_CASC_DIR=<Ordner mit Dateien je FDID>
    #[test]
    fn echter_plan() {
        let (Ok(p), Ok(_)) = (std::env::var("GROLLO_TEST_SNAP"), std::env::var("GROLLO_CASC_DIR")) else { return };
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let t = std::time::Instant::now();
        let c = Casc::open(Path::new("."), "wowf", Path::new("x"), Path::new("x")).unwrap();
        let g = GearDb::load(&c, &data.join("dbd")).unwrap();
        println!("{} Verzauberungen, {} Items, {:.2}s", g.enchants.len(), g.items.len(), t.elapsed().as_secs_f32());
        let s = SnapData::load(Path::new(&p)).unwrap();
        let (cl, pts) = match std::env::var("GROLLO_TEST_CLASS").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.to_string(), b.parse::<usize>().unwrap()))) {
            Some((c, t)) => { let mut p = [0; 3]; p[t - 1] = 30; (c, p) } None => (s.ch().get("classToken").s().to_string(), items::tree_points(&s)) };
        unsafe { std::env::set_var("GROLLO_DATA", &data) };
        let (w, note) = items::weights_for(&cl, pts);
        assert!(!w.is_empty());
        let p = plan_with(&s, &g, &w, note, 0);
        println!("{cl} {}", p.note);
        for r in &p.rows {
            println!("{:<13} {:<28} iLvl {:<3} {:>5.1} {:>5} {} [{}]", crate::snapdata::slot_name(r.slot), r.name, r.ilvl, r.score, r.pct.map(|x| format!("{x}%")).unwrap_or_default(), if r.swap { "TAUSCHEN" } else { "" }, r.enchanted);
            if let Some(e) = &r.ench { println!("      + {} ({}) +{:.1} {:?} {:?}", e.name, e.effect, e.gain, e.mats, e.cost); }
            for o in &r.offers { println!("      AH {} {} +{:.1} {} {}", o.name, o.price, o.gain, o.why, o.affordable); }
            for o in &r.search { println!("      ? {} (ab {}) +{:.1} {}", o.name, o.level, o.gain, o.why); }
        }
        assert!(p.rows.iter().all(|r| r.pct.is_none_or(|x| x >= 0)));
    }
}
