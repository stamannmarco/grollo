//! Tab NÄCHSTES: was als Nächstes dran ist (Talentplan, EP-Booster, neue Zauber, Berufe, Einkaufsliste, EP-Prognose, Dungeons)
use super::{badge, dim, mini_bar, money, section, AMBER, DIM, GREEN, RED, TEXT};
use bevy_egui::egui;
use egui::{Color32, RichText};
use grollo::guide::{self as g};
use grollo::lua::Lv;
use grollo::{t, tf};

/// Rezeptfarbe wie im Spiel: 0 orange, 1 gelb, 2 grün, 3 grau
pub fn diff_col(d: i64) -> Color32 { match d { 0 => Color32::from_rgb(255, 128, 64), 1 => Color32::YELLOW, 2 => Color32::from_rgb(64, 191, 64), _ => Color32::from_rgb(128, 128, 128) } }
const CYAN: Color32 = Color32::from_rgb(90, 200, 230);
const YEL: Color32 = Color32::YELLOW;

fn sources(ui: &mut egui::Ui, label: &str, src: &[&g::Source]) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(label).color(DIM).small());
        for (k, s) in src.iter().enumerate() {
            if k > 0 { ui.label(RichText::new("·").color(DIM).small()); }
            ui.hyperlink_to(RichText::new(s.name).color(DIM).small(), s.url);
        }
    });
}


pub fn tab_next(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let lvl = s.level();
    let have = g::have_counts(s);
    let hv = |n: &str| have.get(n).copied().unwrap_or(0);

    // ---- Talente
    let tq = g::talent_queue(s);
    section(ui, &tf!("Talente ({} offen)", "Talents ({} pending)", tq.steps.len()));
    if tq.steps.is_empty() { dim(ui, t!("Plan erfüllt oder keine Talentdaten.", "Plan complete or no talent data.")); }
    egui::Grid::new("tq").num_columns(2).show(ui, |ui| {
        for (k, p) in tq.steps.iter().take(10).enumerate() {
            let now = p.level <= lvl;
            ui.label(RichText::new(if now { t!("jetzt", "now").to_string() } else { tf!("Stufe {}", "Level {}", p.level) }).color(if k == 0 { AMBER } else { DIM }));
            let col = if k == 0 { AMBER } else if p.blocked { YEL } else { TEXT };
            let when = if now { t!("jetzt verteilbar", "available now").to_string() } else { tf!("ab Stufe {}", "from level {}", p.level) };
            ui.label(RichText::new(format!("{} {}/{}{}", p.name, p.rank, p.max, if p.blocked { t!("  (gesperrt)", "  (locked)") } else { "" })).color(col))
                .on_hover_text(tf!("Rang {}/{}\n{when}\n\n{}", "Rank {}/{}\n{when}\n\n{}", p.rank, p.max, p.desc));
            ui.end_row();
        }
    });
    if tq.steps.len() > 10 { ui.label(RichText::new(tf!("… und {} weitere bis Stufe 60", "… and {} more up to level 60", tq.steps.len() - 10)).color(DIM)); }
    if !tq.missing.is_empty() { ui.label(RichText::new(tf!("Nicht im Spiel gefunden: {}", "Not found in game: {}", tq.missing.join(", "))).color(YEL)); }
    sources(ui, t!("Quelle:", "Source:"), &[&g::SRC_KAMI]);
    sources(ui, t!("alternativ:", "alternatives:"), &[&g::SRC_WCT, &g::SRC_METHOD]);
    ui.label(RichText::new(t!("Guides sind sich nicht einig. Der Plan überspringt, was du schon hast.", "Guides disagree. The plan skips what you already have.")).color(DIM).small());

    // ---- EP-Booster
    let b = g::boosters(s);
    let xp_max = s.ch().get("xpMax").n().max(1.0);
    section(ui, t!("EP-Booster", "XP boosters"));
    egui::Grid::new("boost").num_columns(2).show(ui, |ui| {
        ui.label(RichText::new(t!("Erholt", "Rested")).color(DIM));
        let tx = if b.rested > 0 { RichText::new(tf!("{} EP  ({:.0} % einer Stufe)", "{} XP  ({:.0} % of a level)", b.rested, b.rested as f64 / xp_max * 100.0)).color(CYAN) }
            else { RichText::new(t!("leer: im Gasthaus oder Schlafsack ausloggen", "empty: log out in an inn or sleeping bag")).color(YEL) };
        ui.label(tx).on_hover_text(t!("Doppelte EP für Kills, bis der Vorrat leer ist. Füllt sich beim Ausloggen im Gasthaus, in der Stadt oder im Schlafsack.", "Double XP from kills until it runs out. Refills while logged out in an inn, a city or a sleeping bag."));
        ui.end_row();

        ui.label(RichText::new(t!("Essen", "Food")).color(DIM));
        let total: i64 = b.food.iter().map(|f| f.1).sum();
        let tx = if total > 0 {
            RichText::new(tf!("{total}× Kochessen dabei ({})", "{total}× cooked food with you ({})", b.food.iter().map(|f| f.0.as_str()).collect::<Vec<_>>().join(", "))).color(GREEN)
        } else {
            let mut tx = t!("kein Kochessen in den Taschen", "no cooked food in your bags").to_string();
            if b.bank_food > 0 { tx += &tf!(", {}× in der Bank", ", {}× in the bank", b.bank_food); }
            if !b.cookable.is_empty() { tx += &format!(" · {}: {}", t!("kochbar", "cookable"), b.cookable.iter().take(2).map(|c| format!("{} {}×", c.0, c.1)).collect::<Vec<_>>().join(", ")); }
            RichText::new(tx).color(YEL)
        };
        ui.add(egui::Label::new(tx).wrap()).on_hover_text(t!("Wohlgenährt: fast jedes hergestellte Essen gibt in Forever 15 Min. lang +5 % EP aus Kills. Mind. 10 Sek. essen, geht beim Tod verloren.", "Well Fed: almost any crafted food gives +5 % XP from kills for 15 min in Forever. Eat at least 10 sec, lost on death."));
        ui.end_row();

        ui.label(RichText::new(t!("Schlafsack", "Sleeping bag")).color(DIM));
        let tx = if b.sleeping_bag { RichText::new(t!("im Rucksack ✓ · vor dem Questen 3 Min. hinlegen = +3 % EP", "in your bags ✓ · lie down 3 min before questing = +3 % XP")).color(GREEN) } else { RichText::new(t!("nicht in den Taschen", "not in your bags")).color(DIM) };
        ui.label(tx).on_hover_text(t!("Pro Minute darin liegen +1 % EP (bis 3 Stapel). Zählt als Erholungsgebiet. Dauer laut Guides 1 bis 2 Stunden, die Angaben widersprechen sich.", "Each minute inside gives +1 % XP (up to 3 stacks). Counts as a rest area. Guides say it lasts 1 to 2 hours, sources disagree."));
        ui.end_row();
    });
    sources(ui, t!("Quellen:", "Sources:"), &[&g::SRC_XPB, &g::SRC_BAG]);

    // ---- Neue Zauber
    section(ui, t!("Neue Zauber (aus den Lehrerdaten)", "New spells (from trainer data)"));
    let up = g::upcoming_spells(s);
    if up.is_empty() { dim(ui, t!("Keine Daten. Im Spiel einmal das Fenster deines Klassenlehrers öffnen.", "No data. Open your class trainer window in game once.")); }
    for (lv, list) in up.iter().take(3) {
        ui.label(RichText::new(tf!("Stufe {lv}", "Level {lv}")).color(DIM));
        egui::Grid::new(format!("ns{lv}")).num_columns(2).show(ui, |ui| {
            for sp in list {
                ui.label(RichText::new(format!("  {}", sp.name)).color(CYAN)).on_hover_text(tf!("ab Stufe {}\nLehrer: {}", "from level {}\nTrainer: {}", sp.level, sp.trainers.join(", ")));
                ui.label(RichText::new(if sp.cost > 0 { money(sp.cost) } else { String::new() }).color(DIM));
                ui.end_row();
            }
        });
    }

    // ---- Berufe
    section(ui, t!("Berufe (Guide und deine Daten)", "Professions (guide and your data)"));
    for sk in s.db.get("skills").arr() {
        let (name, rank, max) = (sk.get("name").s(), sk.get("rank").i(), sk.get("max").i());
        let gd = g::guide_for(name);
        let recs = g::recipes_of(s, name);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).color(AMBER).strong());
            mini_bar(ui, rank as f32 / max.max(1) as f32, 120.0, AMBER);
            ui.label(RichText::new(format!("{rank}/{max}")).color(DIM));
        });
        if rank >= max { ui.horizontal(|ui| { badge(ui, t!("Grenze", "Cap"), YEL); ui.label(RichText::new(t!("Skill-Grenze erreicht: erst die nächste Stufe beim Lehrer lernen", "Skill cap reached: learn the next tier at the trainer first")).color(YEL)); }); }
        if let Some(gd) = gd { for r in gd.next_ranks(max) { ui.horizontal_top(|ui| { badge(ui, t!("Nächste Stufe", "Next tier"), CYAN); ui.add(egui::Label::new(RichText::new(format!("{}  ({})", r.text, r.need)).color(CYAN)).wrap()); }); } }
        // beste gelernte Rezepte jetzt (orange/gelb)
        let mut best: Vec<(&Lv, i64)> = recs.iter()
            .filter(|r| r.get("learned").b() && !r.get("difficulty").is_nil() && r.get("difficulty").i() <= 1)
            .map(|r| (r, g::makeable(r, &have))).collect();
        best.sort_by_key(|(r, n)| (r.get("difficulty").i(), -n));
        for (r, n) in best.into_iter().take(3) {
            let reag: Vec<String> = r.get("reagents").arr().iter().map(|x| tf!("  {}× {} (hast {})", "  {}× {} (have {})", x.get("qty").i(), x.get("name").s(), hv(x.get("name").s()))).collect();
            let kind = if r.get("difficulty").i() == 0 { t!("orange: sicherer Skillpunkt", "orange: guaranteed skill point") } else { t!("gelb: meistens ein Skillpunkt", "yellow: usually a skill point") };
            ui.horizontal(|ui| {
                ui.label(RichText::new("+").color(GREEN).strong());
                ui.label(RichText::new(r.get("name").s()).color(diff_col(r.get("difficulty").i())));
                ui.label(RichText::new(if n > 0 { tf!("jetzt skillbar · Material für {n}×", "skill up now · materials for {n}×") } else { t!("jetzt skillbar · Material fehlt", "skill up now · materials missing").into() }).color(if n > 0 { GREEN } else { DIM }));
            }).response.on_hover_text(tf!("{kind}\nReagenzien:\n{}", "{kind}\nReagents:\n{}", reag.join("\n")));
        }
        if let Some(gd) = gd {
            for &(a, bb, rname, note) in gd.route.iter().filter(|r| r.1 > rank - 5 && r.0 < rank + 60) {
                let r = recs.iter().find(|x| x.get("name").s() == rname);
                let cur = rank >= a && rank < bb;
                let state = match r { None => t!("(nicht in deiner Liste)", "(not in your list)"), Some(x) if !x.get("learned").b() => t!("(noch lernen)", "(learn first)"), _ => "" };
                let n = r.map(|x| g::makeable(x, &have)).unwrap_or(0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} {a}–{bb}", if cur { "▸" } else { "  " })).color(if cur { AMBER } else { DIM }));
                    ui.label(RichText::new(rname).color(r.map(|x| diff_col(x.get("difficulty").i())).unwrap_or(DIM)));
                    if !state.is_empty() { ui.label(RichText::new(state).color(if r.is_some() { YEL } else { DIM })); }
                    if n > 0 { ui.label(RichText::new(tf!("Material für {n}×", "materials for {n}×")).color(GREEN)); }
                }).response.on_hover_text(format!("Guide: Skill {a}–{bb}\n{note}"));
            }
            sources(ui, t!("Quelle:", "Source:"), gd.src);
        } else { ui.label(RichText::new(t!("Kein Guide hinterlegt (Sammelberuf).", "No guide available (gathering profession).")).color(DIM).small()); }
    }

    // ---- Einkaufsliste
    section(ui, t!("Einkaufsliste (bis zur nächsten Grenze)", "Shopping list (up to the next cap)"));
    let herb = s.db.get("skills").arr().iter().find(|x| matches!(x.get("name").s(), "Kräuterkunde" | "Herbalism")).map(|x| x.get("rank").i()).unwrap_or(0);
    let mut any = false;
    for sk in s.db.get("skills").arr() {
        let Some(p) = g::shopping_plan(s, sk.get("name").s(), sk.get("rank").i(), sk.get("max").i()) else { continue };
        if p.steps.is_empty() { continue; }
        any = true;
        ui.label(RichText::new(format!("{}  {} → {}", sk.get("name").s(), sk.get("rank").i(), p.reached)).color(AMBER));
        for st in &p.steps {
            let tag = match st.learned { Some(true) => "", Some(false) => t!("  (lernen)", "  (learn)"), None => "  (?)" };
            ui.label(RichText::new(tf!("    {}–{}  {}  ca. {}×{tag}", "    {}–{}  {}  approx. {}×{tag}", st.from, st.to, st.name, st.crafts)).color(if st.learned == Some(false) { YEL } else { TEXT }))
                .on_hover_text(t!("Ungefähre Anzahl zum Herstellen (+20 % Puffer, weil gelbe und grüne Rezepte nicht immer Punkte geben)", "Approximate number of crafts (+20 % buffer, since yellow and green recipes do not always give points)"));
        }
        let mut need = p.need.clone();
        need.sort_by_key(|(n, q)| -(q - hv(n)));
        egui::Grid::new(format!("shop{}", sk.get("name").s())).num_columns(3).show(ui, |ui| {
            for (n, q) in need {
                let h = hv(&n);
                let miss = (q - h).max(0);
                let src = match g::herb_skill(&n) {
                    Some(hs) if herb >= hs => RichText::new(t!("selbst pflückbar", "you can gather it")).color(GREEN),
                    Some(hs) => RichText::new(tf!("pflücken ab {hs}", "gather from {hs}")).color(YEL),
                    None if g::VENDOR_ITEMS.contains(&n.as_str()) => RichText::new(t!("Händler", "Vendor")).color(CYAN),
                    None => RichText::new(""),
                };
                ui.label(RichText::new(format!("  {n}")).color(TEXT));
                ui.label(src);
                ui.label(RichText::new(format!("{h}/{q} {}", if miss > 0 { format!("(−{miss})") } else { "✓".into() })).color(if miss > 0 { RED } else { GREEN }));
                ui.end_row();
            }
        });
    }
    if !any { dim(ui, t!("Nichts zu planen (Grenze erreicht oder keine Route).", "Nothing to plan (cap reached or no route).")); }
    sources(ui, t!("Route aus den Berufs-Guides · Kräuter-Skill:", "Route from profession guides · herb skill:"), &[&g::SRC_HERB]);

    // ---- EP-Prognose
    section(ui, t!("EP-Prognose", "XP forecast"));
    if let Some(rate) = s.xp_rate {
        let h = (s.ch().get("xpMax").n() - s.ch().get("xp").n()) / rate;
        ui.label(RichText::new(tf!("Stufe {} in {}   ({:.0} EP/h)", "Level {} in {}   ({:.0} XP/h)", lvl + 1, g::dur(h * 3600.0), rate)).color(AMBER));
    }
    let lt = g::level_times(s);
    if !lt.is_empty() {
        let mx = lt.iter().map(|r| r.1).fold(1.0, f64::max);
        egui::Grid::new("lt").num_columns(3).spacing([10.0, 3.0]).show(ui, |ui| {
            for (l, secs, running) in lt {
                ui.label(RichText::new(tf!("Stufe {l}", "Level {l}")).color(if running { YEL } else { DIM }));
                mini_bar(ui, (secs / mx) as f32, 180.0, if running { YEL } else { AMBER });
                ui.label(RichText::new(format!("{}{}", g::dur(secs), if running { t!(" (läuft)", " (running)") } else { "" })).color(if running { YEL } else { TEXT }));
                ui.end_row();
            }
        });
    } else if s.xp_rate.is_none() { dim(ui, t!("Noch zu wenig Spielzeit gemessen. Grollo zählt ab jetzt die Zeit je Stufe und die EP pro Stunde selbst.", "Not enough play time measured yet. From now on Grollo tracks time per level and XP per hour itself.")); }
    let sessions = s.db.get("sessions").arr();
    if let Some(se) = sessions.last() {
        let secs = se.get("stop").n() - se.get("start").n();
        let gold = se.get("money").i() - se.get("money0").i();
        ui.label(RichText::new(tf!("Letzte Sitzung: {} · {} EP · {} Kills · {} Quests · {} Tode · Gold {}{}", "Last session: {} · {} XP · {} kills · {} quests · {} deaths · gold {}{}",
            g::dur(secs), s.session_xp(se).unwrap_or(0.0) as i64, se.get("kills").i(), se.get("quests").i(), se.get("deaths").i(),
            if gold < 0 { "−" } else { "+" }, money(gold.abs()))).color(DIM));
    }

    // ---- Dungeon-Planer
    section(ui, &tf!("Dungeon-Planer (Stufe {} bis {})", "Dungeon planner (level {} to {})", lvl - 1, lvl + 5));
    egui::Grid::new("dplan").num_columns(3).show(ui, |ui| {
        for &(de, en, lo, hi, neu, zone) in g::DUNGEONS.iter().filter(|d| d.3 >= lvl - 1 && d.2 <= lvl + 5) {
            let n = g::dungeon_runs(s, de, en);
            let col = if lvl < lo { YEL } else if lvl <= hi { GREEN } else { DIM };
            let pos = (((lvl - lo) as f64 / (hi - lo).max(1) as f64).clamp(0.0, 1.0) * 8.0).round() as usize;
            let done = if n > 1 { format!(" ✓{n}×") } else if n == 1 { " ✓".into() } else { String::new() };
            ui.label(RichText::new(format!("{lo}–{hi}")).color(col));
            let shown = if grollo::i18n::en() { en } else { de };
            ui.label(RichText::new(format!("{shown}{}{done}", if neu { t!(" [neu]", " [new]") } else { "" })).color(if n > 0 { GREEN } else { TEXT }))
                .on_hover_text(tf!("{en}\nStufe {lo}–{hi} (Gruppenempfehlung)\nOrt: {zone}\n{}\n\n{}", "{en}\nLevel {lo}–{hi} (group recommendation)\nLocation: {zone}\n{}\n\n{}",
                    if neu { t!("NEU in Forever", "NEW in Forever") } else { t!("Klassischer Dungeon", "Classic dungeon") },
                    if n > 0 { tf!("schon {n}× gelaufen", "run {n}× already") } else { t!("noch nicht gelaufen", "not run yet").into() }));
            ui.label(RichText::new(format!("{}●{}", "·".repeat(pos), "·".repeat(8 - pos))).color(DIM));
            ui.end_row();
        }
    });
    ui.label(RichText::new(t!("● deine Stufe im Bereich · Grün: passt jetzt · Gelb: bald (andere Seiten nennen teils 2 bis 5 Stufen weniger)", "● your level in the range · Green: fits now · Yellow: soon (other sites partly say 2 to 5 levels lower)")).color(DIM).small());
    sources(ui, t!("Quelle:", "Source:"), &[&g::SRC_DUN]);

    // ---- Vorbereitung: Quests vor dem Dungeon holen (data\dungeons.json)
    let prep = g::dungeon_prep();
    let faction = s.ch().get("faction").s();
    let quest_titles: Vec<&str> = s.db.get("quests").arr().iter().map(|q| q.get("title").s()).collect();
    let mut any = false;
    for &(de, en, lo, hi, _, _) in g::DUNGEONS.iter().filter(|d| d.3 >= lvl - 1 && d.2 <= lvl + 5) {
        let Some(d) = prep["dungeons"].get(en) else { continue };
        let qs: Vec<&serde_json::Value> = d["quests"].as_array().map(|a| a.iter().filter(|q| {
            let f = q["faction"].as_str().unwrap_or("Neutral");
            f == "Neutral" || faction.is_empty() || f == faction
        }).collect()).unwrap_or_default();
        if qs.is_empty() { continue; }
        if !any { section(ui, t!("Dungeon-Vorbereitung (Quests vorher holen)", "Dungeon prep (pick up quests first)")); any = true; }
        egui::CollapsingHeader::new(RichText::new(format!("{}  ({lo}–{hi}) · {} Quests", if grollo::i18n::en() { en } else { de }, qs.len())).color(AMBER)).id_salt(format!("prep{en}")).show(ui, |ui| {
            for q in qs {
                let name = q["name"].as_str().unwrap_or("?");
                let have = quest_titles.iter().any(|t| t.eq_ignore_ascii_case(name));
                let txt = format!("{} [{}] {name} · {}{}", if have { "✓" } else { "·" }, q["level"].as_i64().unwrap_or(0), q["giver"].as_str().unwrap_or(""),
                    q["note"].as_str().filter(|n| !n.is_empty()).map(|n| format!(" · {n}")).unwrap_or_default());
                ui.add(egui::Label::new(RichText::new(txt).color(if have { GREEN } else { TEXT })).wrap());
            }
            if let Some(u) = d["source"].as_str() { ui.hyperlink_to(RichText::new(t!("↗ Warcraft Tavern Questliste", "↗ Warcraft Tavern quest list")).color(DIM).small(), u); }
        });
    }
    if any { ui.label(RichText::new(t!("Quest- und NPC-Namen auf Englisch wie in der Quelle · laut Quelle weitgehend wie in Classic", "Quest and NPC names as in the source · per source largely the same as in Classic")).color(DIM).small()); }

    // ---- Dungeon-Statistik
    dungeon_stats_section(ui, s);
}

/// Eigene Lauf-Statistik (Dungeons und Raids), auch im Endgame-Tab
pub fn dungeon_stats_section(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    section(ui, t!("Deine Dungeon- und Raid-Läufe", "Your dungeon and raid runs"));
    let ds = g::dungeon_stats(s);
    if ds.is_empty() { dim(ui, t!("Noch keine Läufe. Grollo zählt ab jetzt jeden Dungeon- und Raidbesuch mit (Dauer, Kills, Bosse, EP, Gold, Tode).", "No runs yet. From now on Grollo records every dungeon and raid visit (time, kills, bosses, XP, gold, deaths).")); }
    egui::Grid::new("dstat").num_columns(2).show(ui, |ui| {
        for d in ds {
            let avg = if d.runs > 0 { format!(" · Ø {}", g::dur(d.secs / d.runs as f64)) } else { String::new() };
            ui.label(RichText::new(&d.name).color(if d.raid { AMBER } else { TEXT }))
                .on_hover_text(tf!("Läufe: {}\nKills: {} · EP: {} · Gold: {}\nTode: {}\n\nBosse ({}):\n{}", "Runs: {}\nKills: {} · XP: {} · gold: {}\nDeaths: {}\n\nBosses ({}):\n{}",
                    d.runs, d.kills, d.xp, money(d.gold), d.deaths, d.bosses.len(), d.bosses.join("\n")));
            ui.label(RichText::new(tf!("{}× · {} Bosse · {} Tode{avg}", "{}× · {} bosses · {} deaths{avg}", d.runs, d.bosses.len(), d.deaths)).color(DIM));
            ui.end_row();
        }
    });
}
