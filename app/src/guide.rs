//! „Nächstes“: Guide-Daten (WoW Forever, recherchiert 29.11.2026 – übernommen aus dem Browser-Dashboard)
//! plus Auswertung gegen die Snapshot-/Addon-Daten: Talentplan, neue Zauber, Berufsrouten, Einkaufsliste,
//! EP-Booster, Dungeon-Planer, Dungeon-Statistik.
use crate::lua::Lv;
use crate::snapdata::SnapData;
use std::collections::{BTreeMap, HashMap};

pub struct Source { pub name: &'static str, pub url: &'static str }
pub const SRC_KAMI: Source = Source { name: "Kami-Labs: Gebrechen-Leveling 10–60 (nach Mobalytics, 12.11.2026)", url: "https://kami-labs.fr/en/wow-forever/build-demoniste-affliction-leveling-wow-forever/" };
pub const SRC_WCT: Source = Source { name: "Warcraft Tavern: Warlock Leveling (Endbuild 41/7/3)", url: "https://www.warcrafttavern.com/forever/guides/warlock-leveling/" };
pub const SRC_METHOD: Source = Source { name: "Method: Warlock Leveling (16.11.2026)", url: "https://www.method.gg/wow-forever/wow-forever-warlock-leveling-guide-and-talents" };
pub const SRC_ALCH_M: Source = Source { name: "Method: Alchemie (15.11.2026)", url: "https://www.method.gg/wow-forever/alchemy-in-wow-forever-leveling-guide-and-trainers" };
pub const SRC_ALCH_R: Source = Source { name: "RankedBoost: Alchemie (18.11.2026)", url: "https://rankedboost.com/world-of-warcraft/forever/professions/alchemy-leveling/" };
pub const SRC_FA: Source = Source { name: "Warcraft Tavern: Erste Hilfe", url: "https://www.warcrafttavern.com/forever/guides/first-aid-leveling/" };
pub const SRC_FA_M: Source = Source { name: "Method: Erste Hilfe (15.11.2026)", url: "https://www.method.gg/wow-forever/first-aid-in-wow-forever-1-300-leveling-guide-and-trainers" };
pub const SRC_COOK: Source = Source { name: "Warcraft Tavern: Kochkunst", url: "https://www.warcrafttavern.com/forever/guides/cooking-leveling/" };
pub const SRC_FISH: Source = Source { name: "Method: Angeln (03.11.2026)", url: "https://www.method.gg/wow-forever/fishing-in-wow-forever-leveling-guide-fishing-items-trainers" };
pub const SRC_XPB: Source = Source { name: "Warcraft Tavern: Experience & Rested XP (Forever)", url: "https://www.warcrafttavern.com/forever/guides/experience/" };
pub const SRC_BAG: Source = Source { name: "Warcraft Tavern: Cozy Sleeping Bag (Forever)", url: "https://www.warcrafttavern.com/forever/guides/cozy-sleeping-bag/" };
pub const SRC_DUN: Source = Source { name: "PC Games: Alle Dungeons in WoW Forever (04.11.2026)", url: "https://www.pcgames.de/World-of-Warcraft-Spiel-42971/Tipps/wow-forever-dungeons-1557420/" };
pub const SRC_HERB: Source = Source { name: "RankedBoost: Kräuterkunde (18.11.2026)", url: "https://rankedboost.com/world-of-warcraft/forever/professions/herbalism-leveling/" };

/// Talentreihenfolge Kami-Labs (40 Gebrechen / 11 Zerstörung), Ziel-Ränge kumulativ
const TALENT_PLAN: &[(&str, i64)] = &[
    ("Verbesserte Verderbnis", 5), ("Unterdrückung", 4), ("Verbessertes Entziehen", 1),
    ("Verbessertes Entziehen", 3), ("Teufelskonzentration", 3), ("Seelenernte", 2), ("Einbruch der Nacht", 2), ("Grimmige Reichweite", 1),
    ("Lebensentzug", 1), ("Seelenentzug", 3), ("Grimmige Reichweite", 2), ("Schattenbeherrschung", 5),
    ("Zermürben", 1), ("Verbessertes Omen der Pein", 2), ("Pandemie", 3), ("Fluch verstärken", 1), ("Fluch der Erschöpfung", 1), ("Böswilligkeit", 2),
    ("Verbesserter Schattenblitz", 5), ("Verderben", 5), ("Schattenbrand", 1),
];

pub struct RankStep { pub text: &'static str, pub need: &'static str, when: fn(i64) -> bool }
pub struct ProfGuide { pub prof: &'static str, pub src: &'static [&'static Source], pub route: &'static [(i64, i64, &'static str, &'static str)], pub ranks: &'static [RankStep] }

pub const PROF_GUIDE: &[ProfGuide] = &[
    ProfGuide { prof: "Alchimie", src: &[&SRC_ALCH_M, &SRC_ALCH_R], route: &[
        (120, 135, "Geringer Manatrank", "Method"), (135, 150, "Feueröl", "Method"), (150, 165, "Elixier der Feuermacht", "Method"),
        (155, 180, "Elixier der geringen Verteidigung", "RankedBoost"), (165, 205, "Manatrank", "Method 165–195, RankedBoost 180–205"),
        (195, 230, "Naturschutztrank", "Method · Rezept bei Glyx Brewright, Beutebucht (28.1, 78.1)"), (205, 220, "Elixier der Beweglichkeit", "RankedBoost"),
        (220, 245, "Katzenaugentrunk", "RankedBoost")],
      ranks: &[RankStep { when: |m| m < 300, text: "Artisan (bis 300) bei Rogvar, Sümpfe des Elends (48.5, 55.8)", need: "Stufe 35 · Skill 200 laut Method (evtl. 225)" }] },
    ProfGuide { prof: "Erste Hilfe", src: &[&SRC_FA, &SRC_FA_M], route: &[
        (180, 210, "Schwerer Seidenverband", "2× Seidenstoff"), (210, 240, "Magiestoffverband", "Handbuch bei Balai Lok'Wein, Brackenwall (36.4, 30.4)"),
        (240, 260, "Schwerer Magiestoffverband", "2× Magiestoff"), (260, 290, "Runenstoffverband", "1× Runenstoff"), (290, 300, "Schwerer Runenstoffverband", "2× Runenstoff")],
      ranks: &[RankStep { when: |m| m < 300, text: "Artisan (bis 300): Quest „Triage“ bei Doktor Gregory Victor, Hammerfall, Arathihochland (73.4, 36.8)", need: "Skill 225 · Stufe 35" }] },
    ProfGuide { prof: "Kochkunst", src: &[&SRC_COOK], route: &[
        (150, 175, "Scharfe Muscheln nach Goblin-Art", "Muschelfleisch + Scharfe Gewürze"), (175, 225, "Mithrilkopfforelle", "Rezept bei Kelsey Yance, Beutebucht (28.2, 74.4)"),
        (225, 300, "Rotkiemenfilet", "Rezept bei Kelsey Yance, Beutebucht")],
      ranks: &[
        RankStep { when: |m| m <= 150, text: "Expert (bis 225): Expertenkochbuch bei Wulan, Schattenflucht, Desolace (26.2, 69.8), auch im Auktionshaus", need: "Skill 125" },
        RankStep { when: |m| m > 150 && m < 300, text: "Artisan (bis 300): Quest „Clamlette Surprise“ bei Dirge Quikcleave, Gasthaus Gadgetzan, Tanaris (52.6, 28.1)", need: "Skill 225 · Stufe 35 · 12 Giant Egg, 10 Zesty Clam Meat, 20 Alterac Swiss" }] },
    ProfGuide { prof: "Angeln", src: &[&SRC_FISH], route: &[],
      ranks: &[
        RankStep { when: |m| m <= 150, text: "Expert (bis 225): Buch „Expert Fishing – The Bass and You“ bei Old Man Heming, Beutebucht (27.4, 77.0), 1g, auch im Auktionshaus", need: "Skill 125 · Stufe 20 (Warcraft Tavern nennt teils 150)" },
        RankStep { when: |m| m > 150 && m < 300, text: "Artisan (bis 300): Quest bei Nat Pagle, Insel SW von Theramore, Düstermarschen (58.6, 60.0)", need: "Skill 225 · Stufe 35" }] },
];
impl ProfGuide { pub fn next_ranks(&self, max: i64) -> impl Iterator<Item = &RankStep> { self.ranks.iter().filter(move |r| (r.when)(max)) } }
pub fn guide_for(prof: &str) -> Option<&'static ProfGuide> { PROF_GUIDE.iter().find(|g| g.prof == prof) }

/// (deutsch, englisch = Name im ForeverDungeonJournal, von, bis, neu in Forever, Ort)
pub const DUNGEONS: &[(&str, &str, i64, i64, bool, &str)] = &[
    ("Ragefireabgrund", "Ragefire Chasm", 13, 18, false, "Orgrimmar"), ("Halle der Thanen", "The Hall of Thanes", 13, 20, true, "Eisenschmiede (Allianz-Gebiet)"),
    ("Ruinen von Lordaeron", "Ruins of Lordaeron", 15, 22, true, "Tirisfal"), ("Höhlen des Wehklagens", "Wailing Caverns", 15, 24, false, "Brachland"),
    ("Die Todesminen", "The Deadmines", 17, 26, false, "Westfall"), ("Burg Schattenfang", "Shadowfang Keep", 20, 30, false, "Silberwald"),
    ("Tiefschwarze Grotte", "Blackfathom Deeps", 24, 32, false, "Eschental"), ("Das Verlies", "The Stockade", 24, 32, false, "Sturmwind"),
    ("Ausgrabungsstätte", "Excavation Site", 26, 33, true, "Sumpfland"), ("Stadt Dalaran", "City of Dalaran", 28, 35, true, "Alteracgebirge"),
    ("Gnomeregan", "Gnomeregan", 29, 38, false, "Dun Morogh"), ("Kral der Klingenhauer", "Razorfen Kraul", 29, 38, false, "Brachland"),
    ("Scharlachrotes Kloster: Friedhof", "Scarlet Monastery: Graveyard", 30, 38, false, "Tirisfal"), ("Scharlachrotes Kloster: Bibliothek", "Scarlet Monastery: Library", 33, 41, false, "Tirisfal"),
    ("Scharlachrotes Kloster: Waffenkammer", "Scarlet Monastery: Armory", 36, 44, false, "Tirisfal"), ("Scharlachrotes Kloster: Kathedrale", "Scarlet Monastery: Cathedral", 38, 46, false, "Tirisfal"),
    ("Die Versunkene Stadt", "The Drowned City", 35, 40, true, "Schlingendorntal"),
    ("Festung Krol'dok", "Krol'dok Stronghold", 40, 45, true, "Riverglades"), ("Uldaman", "Uldaman", 41, 51, false, "Ödland"),
    ("Zul'Farrak", "Zul'Farrak", 44, 54, false, "Tanaris"), ("Maraudon", "Maraudon", 46, 55, false, "Desolace"), ("Alcaz-Gefängnis", "Alcaz Island Prison", 48, 53, true, "Düstermarschen"),
    ("Versunkener Tempel", "Sunken Temple", 50, 60, false, "Sümpfe des Elends"), ("Schwarzfelstiefen", "Blackrock Depths", 52, 60, false, "Brennende Steppe"),
];

/// Kräuter-Mindestskill (laut RankedBoost/Warcraft Tavern wie im Original)
pub const HERB_SKILL: &[(&str, i64)] = &[("Friedensblume", 1), ("Silberblatt", 1), ("Erdwurzel", 15), ("Maguskönigskraut", 50), ("Wilddornrose", 70), ("Würgetang", 85), ("Beulengras", 100),
    ("Wildstahlblume", 115), ("Grabmoos", 120), ("Königsblut", 125), ("Lebenswurz", 150), ("Blassblatt", 160), ("Golddorn", 170), ("Khadgars Schnurrbart", 185), ("Winterbiss", 195),
    ("Feuerblüte", 205), ("Lila Lotus", 210), ("Arthas' Tränen", 220), ("Sonnengras", 230), ("Blindkraut", 235), ("Geisterpilz", 245), ("Gromsblut", 250), ("Goldener Sansam", 260),
    ("Traumblatt", 270), ("Bergsilbersalbei", 280), ("Pestblüte", 285), ("Eiskappe", 290), ("Schwarzer Lotus", 300)];
pub const VENDOR_ITEMS: &[&str] = &["Leere Phiole", "Verbleite Phiole", "Kristallphiole", "Milde Gewürze", "Scharfe Gewürze", "Feine Gewürze", "Erfrischendes Quellwasser", "Einfaches Holz"];
pub fn herb_skill(name: &str) -> Option<i64> { HERB_SKILL.iter().find(|h| h.0 == name).map(|h| h.1) }

// ------------------------------------------------------------------ Auswertung

/// Anzahl je Itemname in Taschen + Bank
pub fn have_counts(s: &SnapData) -> HashMap<String, i64> {
    let mut h = HashMap::new();
    for it in s.bag_items().into_iter().chain(s.bank_items()) { *h.entry(it.get("name").s().to_string()).or_insert(0) += it.get("count").i().max(1); }
    h
}
/// Wie oft lässt sich ein Rezept mit dem vorhandenen Material herstellen?
pub fn makeable(r: &Lv, have: &HashMap<String, i64>) -> i64 {
    let rg = r.get("reagents").arr();
    if rg.is_empty() { return 0; }
    rg.iter().map(|g| have.get(g.get("name").s()).copied().unwrap_or(0) / g.get("qty").i().max(1)).min().unwrap_or(0)
}
pub fn recipes_of<'a>(s: &'a SnapData, prof: &str) -> &'a [Lv] { s.db.get("recipes").get(prof).get("recipes").arr() }

pub struct TalentStep { pub name: String, pub rank: i64, pub max: i64, pub desc: String, pub level: i64, pub blocked: bool }
pub struct TalentQueue { pub steps: Vec<TalentStep>, pub missing: Vec<String>, pub source: String }

/// Build-Code aus einem Talentrechner-Link (Warcraft Tavern / warcraftdb: `…#?t=A0011…`) oder der Code selbst
pub fn parse_talent_code(input: &str) -> Option<String> {
    let s = input.trim();
    let code = match s.find("t=") { Some(i) if s.contains("talent") || s.contains('#') || s.contains('?') => &s[i + 2..], _ => s };
    let code: String = code.chars().take_while(|c| *c != '&' && !c.is_whitespace()).collect();
    (code.starts_with(['A', 'B', 'C']) && code.len() > 1 && code.chars().all(|c| matches!(c, 'A'..='C' | '0'..='9' | 'a'..='z'))).then_some(code)
}

/// Talentknoten nach (Baum, Reihe, Spalte): die Bäume liegen im Spiel nebeneinander (posX), 600 Einheiten je Feld
fn talent_grid(s: &SnapData) -> HashMap<(usize, i64, i64), &Lv> {
    let nodes: Vec<&Lv> = s.db.path("talents.traits.trees").arr().iter().flat_map(|t| t.get("nodes").arr()).filter(|n| !n.get("entries").idx(0).is_nil()).collect();
    let mut xs: Vec<i64> = nodes.iter().map(|n| n.get("posX").i()).collect();
    xs.sort(); xs.dedup();
    // Bänder: Lücke > 1200 trennt Bäume
    let mut bases = vec![];
    for (i, &x) in xs.iter().enumerate() { if i == 0 || x - xs[i - 1] > 1200 { bases.push(x); } }
    let min_y = nodes.iter().map(|n| n.get("posY").i()).min().unwrap_or(0);
    let mut g = HashMap::new();
    for n in nodes {
        let x = n.get("posX").i();
        let tree = bases.iter().rposition(|&b| x >= b).unwrap_or(0);
        let col = ((x - bases[tree]) as f64 / 600.0).round() as i64;
        let tier = ((n.get("posY").i() - min_y) as f64 / 600.0).round() as i64;
        g.insert((tree, tier, col), n);
    }
    g
}

/// Code -> Punkte in Reihenfolge als (Talentname, Rang nach diesem Punkt); unbekannte Felder in `missing`
pub fn decode_talents(s: &SnapData, code: &str) -> (Vec<(String, i64)>, Vec<String>) {
    let g = talent_grid(s);
    let (mut tree, mut out, mut missing) = (usize::MAX, vec![], vec![]);
    let mut have: HashMap<String, i64> = HashMap::new();
    for ch in code.chars() {
        if let Some(t) = "ABC".find(ch) { tree = t; continue; }
        let v = if ch.is_ascii_digit() { ch as i64 - 48 } else { ch as i64 - 87 };
        match g.get(&(tree, v / 4, v % 4)) {
            Some(n) => {
                let name = n.get("entries").idx(0).get("name").s().to_string();
                let r = have.entry(name.clone()).or_insert(0);
                *r += 1;
                out.push((name, *r));
            }
            None => missing.push(format!("Baum {} Reihe {} Spalte {}", tree + 1, v / 4 + 1, v % 4 + 1)),
        }
    }
    (out, missing)
}

pub fn talent_queue(s: &SnapData) -> TalentQueue {
    let mut t: HashMap<&str, (i64, i64, bool, &str)> = HashMap::new(); // name -> (rank, max, verfügbar, beschreibung)
    let trees = s.db.path("talents.traits.trees").arr();
    for nd in trees.iter().flat_map(|tr| tr.get("nodes").arr()) {
        let e = nd.get("entries").idx(0);
        if e.is_nil() { continue; }
        let rank = if !nd.get("activeRank").is_nil() { nd.get("activeRank").i() } else { nd.get("rank").i() };
        let max = if !nd.get("maxRank").is_nil() { nd.get("maxRank").i() } else { e.get("maxRanks").i().max(1) };
        t.insert(e.get("name").s(), (rank, max, nd.get("canPurchase").b() || nd.get("isAvailable").b() || rank > 0, e.get("description").s()));
    }
    if t.is_empty() { return TalentQueue { steps: vec![], missing: vec![], source: String::new() }; }
    // Plan: importierter Code des Chars, sonst (nur Hexenmeister) der eingebaute Kami-Labs-Plan
    let (pts, mut missing, source): (Vec<(String, i64)>, Vec<String>, String) = if let Some(code) = crate::profile::talent_code() {
        let (p, m) = decode_talents(s, &code);
        (p, m, crate::t!("importierter Build", "imported build").into())
    } else if s.ch().get("classToken").s() == "WARLOCK" {
        let mut reached: HashMap<&str, i64> = HashMap::new();
        let mut pts = vec![];
        for &(name, target) in TALENT_PLAN {
            let from = reached.get(name).copied().unwrap_or(0);
            for r in from + 1..=target { pts.push((name.to_string(), r)); }
            reached.insert(name, from.max(target));
        }
        (pts, vec![], crate::t!("Kami-Labs-Plan (eingebaut)", "Kami-Labs plan (built in)").into())
    } else { (vec![], vec![], crate::t!("kein Plan: Build-Link im Tab Talente einfügen", "no plan: paste a build link in the Talents tab").into()) };
    for (n, _) in &pts { if !t.contains_key(n.as_str()) && !missing.contains(n) { missing.push(n.clone()); } }
    let spent = trees.iter().map(|tr| tr.get("currency").idx(0)).find(|c| !c.is_nil()).map(|c| c.get("spent").i())
        .filter(|&x| x > 0).unwrap_or_else(|| t.values().map(|v| v.0).sum());
    let steps = pts.into_iter().filter(|(n, r)| t.get(n.as_str()).map(|x| x.0 < *r).unwrap_or(false)).enumerate().map(|(k, (n, r))| {
        let x = t[n.as_str()];
        TalentStep { name: n, rank: r, max: x.1, desc: x.3.to_string(), level: 10 + spent + k as i64, blocked: r == 1 && !x.2 }
    }).collect();
    TalentQueue { steps, missing, source }
}

pub fn trainer_profession(t: &Lv) -> Option<String> {
    const SUF: [&str; 6] = ["lehrling", "geselle", "experte", "fachmann", "großmeister", "meister"];
    for sv in t.get("services").arr() {
        let n = sv.get("name").s();
        let low = n.to_lowercase();
        if let Some(suf) = SUF.iter().find(|s| low.ends_with(*s)) {
            let base = &n[..n.len() - suf.len()];
            if !base.is_empty() && base.chars().all(|c| c.is_alphabetic()) { return Some(base.trim_end_matches('s').to_string()); }
        }
    }
    None
}
/// Lehrer, die zu deinen Berufen/deiner Klasse gehören (fremde Berufslehrer raus)
pub fn my_trainers(s: &SnapData) -> Vec<(&str, &Lv)> {
    let skills: Vec<&str> = s.db.get("skills").arr().iter().map(|x| x.get("name").s()).collect();
    s.db.get("trainers").entries().into_iter().filter(|(_, t)| match trainer_profession(t) {
        None => true,
        Some(p) => skills.iter().any(|sk| !sk.is_empty() && (*sk == p || p.starts_with(sk))),
    }).collect()
}

pub struct NewSpell { pub name: String, pub level: i64, pub cost: i64, pub trainers: Vec<String> }
/// Zauber, die bei deinen Lehrern in den nächsten Stufen dazukommen (nach Stufe gruppiert)
pub fn upcoming_spells(s: &SnapData) -> BTreeMap<i64, Vec<NewSpell>> {
    let lvl = s.level();
    let mut seen: BTreeMap<(i64, String), NewSpell> = BTreeMap::new();
    for (tname, t) in my_trainers(s) {
        let tn = if t.get("trainer").s().is_empty() { tname.to_string() } else { t.get("trainer").s().to_string() };
        for sv in t.get("services").arr() {
            let req = sv.get("levelReq").i();
            if req <= lvl || sv.get("rank").s() == "used" { continue; }
            let e = seen.entry((req, sv.get("name").s().to_string())).or_insert_with(|| NewSpell { name: sv.get("name").s().to_string(), level: req, cost: sv.get("cost").i(), trainers: vec![] });
            if !e.trainers.contains(&tn) { e.trainers.push(tn.clone()); }
        }
    }
    let mut out: BTreeMap<i64, Vec<NewSpell>> = BTreeMap::new();
    for ((lv, _), sp) in seen { out.entry(lv).or_default().push(sp); }
    out
}

pub struct ShopStep { pub from: i64, pub to: i64, pub name: &'static str, pub crafts: i64, pub learned: Option<bool> }
pub struct ShopPlan { pub steps: Vec<ShopStep>, pub need: Vec<(String, i64)>, pub reached: i64 }
/// Route bis zur aktuellen Skill-Grenze + Material (+20 % Puffer, weil gelbe/grüne Rezepte nicht immer Punkte geben)
pub fn shopping_plan(s: &SnapData, prof: &str, rank: i64, max: i64) -> Option<ShopPlan> {
    let g = guide_for(prof)?;
    if g.route.is_empty() || rank >= max { return None; }
    let recs = recipes_of(s, prof);
    let by_name = |n: &str| recs.iter().find(|r| r.get("name").s() == n);
    let mut cur = rank;
    let mut steps = vec![];
    let mut need: Vec<(String, i64)> = vec![];
    while cur < max && steps.len() < 12 {
        let rows: Vec<_> = g.route.iter().filter(|r| r.0 <= cur && r.1 > cur).collect();
        let Some(row) = rows.iter().find(|r| by_name(r.2).map(|x| x.get("learned").b()).unwrap_or(false)).or(rows.first()) else { break };
        let to = row.1.min(max);
        let crafts = (((to - cur) as f64) * 1.2).ceil() as i64;
        let r = by_name(row.2);
        if let Some(r) = r {
            for x in r.get("reagents").arr() {
                let n = x.get("name").s().to_string();
                let q = x.get("qty").i().max(1) * crafts;
                match need.iter_mut().find(|e| e.0 == n) { Some(e) => e.1 += q, None => need.push((n, q)) }
            }
        }
        steps.push(ShopStep { from: cur, to, name: row.2, crafts, learned: r.map(|x| x.get("learned").b()) });
        cur = to;
    }
    Some(ShopPlan { steps, need, reached: cur })
}

pub struct Boosters { pub rested: i64, pub food: Vec<(String, i64)>, pub bank_food: i64, pub cookable: Vec<(String, i64)>, pub sleeping_bag: bool }
pub fn boosters(s: &SnapData) -> Boosters {
    let cook = recipes_of(s, "Kochkunst");
    let outputs: Vec<i64> = cook.iter().map(|r| r.get("output").i()).filter(|&o| o != 0).collect();
    let is_food = |it: &Lv| outputs.contains(&it.get("id").i());
    let mut food: Vec<(String, i64)> = vec![];
    for it in s.bag_items().into_iter().filter(|it| is_food(it)) {
        let n = it.get("name").s().to_string();
        match food.iter_mut().find(|f| f.0 == n) { Some(f) => f.1 += it.get("count").i().max(1), None => food.push((n, it.get("count").i().max(1))) }
    }
    let bank_food = s.bank_items().into_iter().filter(|it| is_food(it)).map(|it| it.get("count").i().max(1)).sum();
    let have = have_counts(s);
    let mut cookable: Vec<(String, i64)> = cook.iter().filter(|r| r.get("learned").b()).map(|r| (r.get("name").s().to_string(), makeable(r, &have))).filter(|x| x.1 > 0).collect();
    cookable.sort_by_key(|x| -x.1);
    Boosters { rested: s.ch().get("restedXP").i(), food, bank_food, cookable, sleeping_bag: s.bag_items().iter().any(|it| it.get("name").s().contains("Schlafsack")) }
}

/// Spielzeit pro Stufe (ForeverXPbar records): (Stufe, Sekunden, läuft noch)
pub fn level_times(s: &SnapData) -> Vec<(i64, f64, bool)> {
    let chars = s.xp.path("records.chars");
    let rec = chars.entries().into_iter().map(|(_, v)| v).max_by_key(|v| v.get("stamp").i());
    let Some(rec) = rec else { return vec![] };
    let times = rec.get("times");
    let mut lv: Vec<(i64, f64)> = times.entries().into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.n()))).collect();
    for (k, v) in times.arr().iter().enumerate() { lv.push((k as i64 + 1, v.n())); }
    lv.sort_by_key(|x| x.0);
    let at = |l: i64| lv.iter().find(|x| x.0 == l).map(|x| x.1);
    let mut rows: Vec<(i64, f64, bool)> = lv.iter().filter_map(|&(l, t)| {
        let end = at(l + 1).or_else(|| (l == rec.get("levelTimerLevel").i()).then(|| rec.get("elapsed").n()))?;
        Some((l, end - t, at(l + 1).is_none()))
    }).filter(|r| r.1 > 0.0).collect();
    if rows.len() > 8 { rows.drain(..rows.len() - 8); }
    rows
}

pub struct DungeonStat { pub name: String, pub runs: i64, pub deaths: i64, pub xp: i64, pub kills: i64, pub secs: f64, pub bosses: Vec<String> }
/// Statistik aus ForeverDungeonJournal (Läufe, Tode, EP, Dauer, Bosse)
pub fn dungeon_stats(s: &SnapData) -> Vec<DungeonStat> {
    let mut agg: BTreeMap<String, DungeonStat> = BTreeMap::new();
    let new = |n: &str| DungeonStat { name: n.to_string(), runs: 0, deaths: 0, xp: 0, kills: 0, secs: 0.0, bosses: vec![] };
    for r in s.fdj.path("runLog.runs").items() {
        let d = r.get("dungeon").s();
        if d.is_empty() { continue; }
        let k = r.get("kills").arr();
        let t0 = k.iter().map(|x| x.get("t").n()).filter(|&t| t > 0.0).fold(f64::INFINITY, f64::min);
        let t1 = [r.get("finalKill").n(), r.get("lastSeen").n()].into_iter().find(|&t| t > 0.0).unwrap_or(t0);
        let a = agg.entry(d.to_string()).or_insert_with(|| new(d));
        a.runs += 1; a.deaths += r.get("deathTimes").items().len() as i64;
        a.xp += k.iter().map(|x| x.get("x").i()).sum::<i64>(); a.kills += k.len() as i64;
        if t0.is_finite() { a.secs += (t1 - t0).max(0.0); }
    }
    for (d, _) in s.fdj.get("rpgKills").entries() { agg.entry(d.to_string()).or_insert_with(|| new(d)); }
    for (d, b) in s.fdj.get("rpgBosses").entries() {
        if let Some(a) = agg.get_mut(d) { a.bosses = b.entries().into_iter().map(|(k, _)| k).filter(|k| !k.chars().all(|c| c.is_ascii_digit())).map(String::from).collect(); }
    }
    agg.into_values().collect()
}
pub fn dungeon_runs(s: &SnapData, en: &str) -> i64 { s.fdj.path("runLog.runs").items().iter().filter(|r| r.get("dungeon").s() == en).count() as i64 }

pub fn dur(secs: f64) -> String {
    let s = secs.max(0.0).round() as i64;
    let (h, m) = (s / 3600, ((s % 3600) as f64 / 60.0).round() as i64);
    if h > 0 { format!("{h}h {m:02}m") } else { format!("{m}m") }
}

static PREP: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
/// Dungeon-Vorbereitung aus data\dungeons.json (Quests vor dem Dungeon holen)
pub fn dungeon_prep() -> &'static serde_json::Value {
    PREP.get_or_init(|| std::fs::read_to_string(crate::profile::data_dir().join("dungeons.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::Value::Null))
}
