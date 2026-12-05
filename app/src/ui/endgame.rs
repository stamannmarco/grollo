//! Tab ENDGAME: was ab Stufe 60 zählt (Raids und IDs, Onyxia-Zugang, Schlüssel, Ruf, episches Reittier, Währungen,
//! Legacy-Punkte über Berufe, eigene Lauf-Statistik) und alle Chars auf einen Blick.
//! Feste Angaben zu WoW Forever stammen aus der verlinkten Quelle (Stand Dezember 2026).
use super::{badge, dim, mini_bar, money, section, AMBER, DIM, GOLD, GREEN, RED, TEXT};
use bevy_egui::egui;
use egui::{Color32, RichText};
use grollo::lua::Lv;
use grollo::snapdata::{CharSummary, SnapData};
use grollo::{t, tf};

const SRC_60: (&str, &str) = ("Conquest Capped: What to do at 60", "https://conquestcapped.com/guides/wow-forever/wow-forever-what-to-do-at-60/");
const CYAN: Color32 = Color32::from_rgb(90, 200, 230);
/// Raids öffnen am 9.12.2026 (UTC)
const RAIDS_OPEN: i64 = 1_796_774_400;

fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
fn en() -> bool { grollo::i18n::en() }

fn source(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t!("Quelle:", "Source:")).color(DIM).small());
        ui.hyperlink_to(RichText::new(SRC_60.0).color(DIM).small(), SRC_60.1);
    });
}

fn in_days(secs: i64) -> String {
    let d = secs as f64 / 86400.0;
    if d >= 1.0 { tf!("in {:.0} Tagen", "in {:.0} days", d.round()) } else { tf!("in {:.0} Std.", "in {:.0} h", (secs as f64 / 3600.0).ceil()) }
}

/// Rufstufe 1..8 als Name
pub(super) fn standing(n: i64) -> &'static str {
    const DE: [&str; 8] = ["Hasserfüllt", "Feindselig", "Unfreundlich", "Neutral", "Freundlich", "Wohlwollend", "Respektvoll", "Ehrfürchtig"];
    const EN: [&str; 8] = ["Hated", "Hostile", "Unfriendly", "Neutral", "Friendly", "Honored", "Revered", "Exalted"];
    let i = (n.clamp(1, 8) - 1) as usize;
    if en() { EN[i] } else { DE[i] }
}
pub(super) fn standing_color(n: i64) -> Color32 {
    match n { 1..=2 => RED, 3 => Color32::from_rgb(230, 140, 60), 4 => Color32::from_rgb(220, 200, 80), 5 => GREEN, 6..=7 => Color32::from_rgb(70, 190, 120), _ => CYAN }
}

/// Hinweise zu wichtigen Endgame-Fraktionen (ID für die klassischen, englischer Name für die neuen)
pub(super) fn faction_note(id: i64, name: &str) -> Option<&'static str> {
    Some(match (id, name) {
        (529, _) => t!("Pestländer, Stratholme, Scholomance · Berufsrezepte ab Wohlwollend und Respektvoll", "Plaguelands, Stratholme, Scholomance · profession recipes at Honored and Revered"),
        (576, _) => t!("Teufelswald, Winterquell · Rezepte, Schmuckstück „Verteidiger der Holzschlundfeste“ bei Ehrfürchtig", "Felwood, Winterspring · recipes, Defender of the Timbermaw trinket at Exalted"),
        (_, "The Watchers") => t!("neu mit 60 · Ringe auf jeder Stufe, Ruf vor allem aus dem Raid Barrow Deeps", "new at 60 · rings at every rank, most rep from the Barrow Deeps raid"),
        (_, "Guardians of Hyjal") => t!("Hyjal · Rousing Seed Pod bei Respektvoll, Wappenrock bei Ehrfürchtig", "Hyjal · Rousing Seed Pod at Revered, tabard at Exalted"),
        (_, "Barkskin Burrow") => t!("Hyjal und Teufelswald · 19 Quests für Stufe 57 bis 59", "Hyjal and Felwood · 19 quests for levels 57 to 59"),
        (_, "Azeroth Commerce Authority") | (_, "Durotar Supply and Logistics") => t!("Rezepte über Merchant's Favor (aus Waylaid Crates)", "recipes via Merchant's Favor (from Waylaid Crates)"),
        _ => return None,
    })
}

/// Hauptstadt-Fraktion je Volk (für den Rabatt beim epischen Reiten)
fn home_faction(race: i64) -> Option<i64> {
    Some(match race { 1 => 72, 2 => 76, 3 => 47, 4 => 69, 5 => 68, 6 => 81, 7 => 54, 8 => 530, _ => return None })
}

pub fn tab_endgame(ui: &mut egui::Ui, s: &SnapData, chars: &[CharSummary]) {
    let lvl = s.level();
    if s.at_max() {
        ui.horizontal(|ui| { badge(ui, t!("Stufe 60", "Level 60"), GOLD); ui.label(RichText::new(t!("Maximalstufe erreicht. Ab hier zählen Ausrüstung, Ruf, Raids und Gold.", "Max level reached. From here on it is about gear, reputation, raids and gold.")).color(TEXT)); });
    } else {
        ui.horizontal_wrapped(|ui| { badge(ui, t!("Vorschau", "Preview"), CYAN); ui.label(RichText::new(tf!("Noch {} Stufen bis 60. Was hier steht, wird dann wichtig, einiges kannst du schon vorbereiten.", "{} levels to go until 60. All of this matters then, some of it you can prepare now.", SnapData::MAX_LEVEL - lvl)).color(DIM)); });
    }

    // ---------------------------------------------------------------- Raids und IDs
    section(ui, t!("Raids", "Raids"));
    let open = now() >= RAIDS_OPEN;
    if !open { ui.label(RichText::new(t!("Die Raids öffnen am 9. Dezember 2026, Zurücksetzen wöchentlich.", "Raids open on December 9, 2026, weekly reset.")).color(AMBER)); }
    let lockouts = s.db.get("lockouts").arr();
    egui::Grid::new("raids").num_columns(3).spacing([12.0, 4.0]).show(ui, |ui| {
        for (name, de, size, bosses, note) in [
            ("The Barrow Deeps", "The Barrow Deeps", 10, 8, t!("kein Zugang nötig", "no attunement")),
            ("Hyjal Summit", "Hyjalgipfel", 20, 13, t!("kein Zugang nötig", "no attunement")),
            ("Onyxia's Lair", "Onyxias Hort", 40, 1, t!("Zugang: Drachenfeuer-Amulett", "attunement: Drakefire Amulet")),
        ] {
            let shown = if en() { name } else { de };
            ui.label(RichText::new(shown).color(GOLD).strong());
            ui.label(RichText::new(tf!("{size} Spieler · {bosses} Bosse · {note}", "{size} players · {bosses} bosses · {note}")).color(DIM));
            // eigene ID für diesen Raid?
            let id = lockouts.iter().find(|l| { let n = l.get("name").s(); n.eq_ignore_ascii_case(name) || n.eq_ignore_ascii_case(de) });
            match id {
                Some(l) => { ui.label(RichText::new(tf!("ID: {}/{} Bosse, frei {}", "ID: {}/{} bosses, resets {}", l.get("killed").i(), l.get("bosses").i(), in_days(l.get("resetAt").i() - now()))).color(RED)); }
                None => { ui.label(RichText::new(if open { t!("frei", "available") } else { "" }).color(GREEN)); }
            }
            ui.end_row();
        }
    });
    // weitere IDs (Dungeons mit ID, andere Raids)
    let other: Vec<&Lv> = lockouts.iter().filter(|l| !["The Barrow Deeps", "Hyjal Summit", "Hyjalgipfel", "Onyxia's Lair", "Onyxias Hort"].iter().any(|n| l.get("name").s().eq_ignore_ascii_case(n))).collect();
    for l in other {
        ui.label(RichText::new(tf!("{} · {}/{} Bosse · frei {}", "{} · {}/{} bosses · resets {}", l.get("name").s(), l.get("killed").i(), l.get("bosses").i(), in_days(l.get("resetAt").i() - now()))).color(DIM));
    }

    // ---------------------------------------------------------------- Onyxia-Zugang und Schlüssel
    section(ui, t!("Zugang und Schlüssel", "Attunement and keys"));
    let keys = s.db.get("keys");
    if keys.is_nil() { dim(ui, t!("Noch keine Daten: einmal im Spiel speichern (ab Addon 0.10).", "No data yet: save once in game (addon 0.10 or newer).")); }
    let has = |id: &str| keys.get(id).i() > 0;
    let horde = s.ch().get("faction").s() == "Horde";
    if !keys.is_nil() {
        if has("16309") {
            ui.horizontal(|ui| { ui.label(RichText::new("✓").color(GREEN)); ui.label(RichText::new(t!("Drachenfeuer-Amulett: Onyxias Hort steht dir offen", "Drakefire Amulet: Onyxia's Lair is open to you")).color(GREEN)); });
        } else {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("✗").color(RED));
                let txt = if horde {
                    t!("Drachenfeuer-Amulett fehlt. Horde: ab Stufe 55 „Warlord's Command“ bei Kriegsherr Goretooth in Kargath (Ödland). Drei Bosse in der Unteren Schwarzfelsspitze, Rexxar, vier Drachen, am Ende das Blut von General Drakkisath (Obere Schwarzfelsspitze).",
                       "Drakefire Amulet missing. Horde: from level 55 \"Warlord's Command\" from Warlord Goretooth in Kargath (Badlands). Three bosses in Lower Blackrock Spire, Rexxar, four dragons, finally the blood of General Drakkisath (Upper Blackrock Spire).")
                } else {
                    t!("Drachenfeuer-Amulett fehlt. Allianz: ab Stufe 48 „Dragonkin Menace“ bei Helendis Riverhorn, Morgans Wacht (Brennende Steppe). Drachkin, Schwarzfelstiefen, eine Szene in Sturmwind, am Ende das Blut von General Drakkisath (Obere Schwarzfelsspitze).",
                       "Drakefire Amulet missing. Alliance: from level 48 \"Dragonkin Menace\" from Helendis Riverhorn, Morgan's Vigil (Burning Steppes). Dragonkin, Blackrock Depths, a scene in Stormwind, finally the blood of General Drakkisath (Upper Blackrock Spire).")
                };
                ui.add(egui::Label::new(RichText::new(txt).color(TEXT)).wrap());
            });
        }
        egui::Grid::new("keys").num_columns(2).spacing([8.0, 2.0]).show(ui, |ui| {
            for (id, de, en_) in [("12344", "Siegel des Aufstiegs (Obere Schwarzfelsspitze)", "Seal of Ascension (Upper Blackrock Spire)"),
                ("18249", "Halbmondschlüssel (Düsterbruch West und Nord, Wochenquest)", "Crescent Key (Dire Maul West and North, weekly quest)"),
                ("11000", "Schattenschmiedeschlüssel (Schwarzfelstiefen)", "Shadowforge Key (Blackrock Depths)"),
                ("13704", "Skelettschlüssel (Scholomance)", "Skeleton Key (Scholomance)"),
                ("12382", "Schlüssel zur Stadt (Stratholme)", "Key to the City (Stratholme)")] {
                let ok = has(id);
                ui.label(RichText::new(if ok { "✓" } else { "·" }).color(if ok { GREEN } else { DIM }));
                ui.label(RichText::new(if en() { en_ } else { de }).color(if ok { TEXT } else { DIM }));
                ui.end_row();
            }
        });
        dim(ui, t!("Je Gruppe reicht ein Schlüssel, ein eigener spart das Warten.", "One key per group is enough, your own saves waiting."));
    }

    // ---------------------------------------------------------------- Episches Reiten
    section(ui, t!("Episches Reittier", "Epic mount"));
    let class = s.ch().get("classToken").s();
    let gold = s.ch().get("moneyCopper").i();
    let reps = s.db.get("reputation").arr();
    let home = home_faction(s.ch().get("raceId").i()).and_then(|id| reps.iter().find(|r| r.get("id").i() == id)).map(|r| r.get("standing").i()).unwrap_or(0);
    let goal = if home >= 6 { 1080 * 10000 } else { 1200 * 10000 };
    let riding = s.db.get("skills").arr().iter().find(|x| matches!(x.get("name").s(), "Reiten" | "Riding")).map(|x| x.get("rank").i()).unwrap_or(0);
    if riding >= 150 {
        ui.label(RichText::new(t!("✓ Geselle-Reiten gelernt", "✓ Journeyman Riding learned")).color(GREEN));
    } else {
        ui.horizontal(|ui| {
            mini_bar(ui, (gold as f32 / goal as f32).min(1.0), 220.0, GOLD);
            ui.label(RichText::new(format!("{} / {}", money(gold), money(goal))).color(if gold >= goal { GREEN } else { TEXT }));
        });
        dim(ui, &if home >= 6 { t!("Geselle-Reiten 1000g plus schnelles Reittier 200g, mit Wohlwollend bei deiner Hauptstadt 10 % günstiger (schon erreicht).", "Journeyman Riding 1000g plus a swift mount 200g, 10 % off at Honored with your home faction (reached).").to_string() }
            else { t!("Geselle-Reiten 1000g plus schnelles Reittier 200g. Mit Wohlwollend bei deiner Hauptstadt 10 % günstiger (1080g).", "Journeyman Riding 1000g plus a swift mount 200g. 10 % off at Honored with your home faction (1080g).").to_string() });
        if matches!(class, "PALADIN" | "WARLOCK") { dim(ui, t!("Paladine und Hexenmeister bekommen ihr Reittier mit 60 über eine Klassenquest.", "Paladins and warlocks get their level 60 mount from a class quest.")); }
    }

    // ---------------------------------------------------------------- Ruf (nur die wichtigen; alle im Tab Ruf & Sammlung)
    section(ui, t!("Ruf: wichtige Fraktionen", "Reputation: key factions"));
    if reps.is_empty() { dim(ui, t!("Noch keine Rufdaten: einmal im Spiel speichern (ab Addon 0.10).", "No reputation data yet: save once in game (addon 0.10 or newer).")); }
    let key: Vec<&Lv> = reps.iter().filter(|r| faction_note(r.get("id").i(), r.get("name").s()).is_some() || Some(r.get("id").i()) == home_faction(s.ch().get("raceId").i())).collect();
    for r in key {
        let (st, min, max, val) = (r.get("standing").i(), r.get("min").n(), r.get("max").n(), r.get("value").n());
        let frac = if max > min { ((val - min) / (max - min)) as f32 } else { 1.0 };
        ui.horizontal(|ui| {
            super::cell(ui, 190.0, RichText::new(r.get("name").s()).color(GOLD));
            mini_bar(ui, frac.clamp(0.0, 1.0), 120.0, standing_color(st));
            ui.label(RichText::new(standing(st)).color(standing_color(st)).small());
        });
        if let Some(n) = faction_note(r.get("id").i(), r.get("name").s()) { ui.label(RichText::new(n).color(DIM).small()); }
    }
    if !reps.is_empty() { dim(ui, t!("Alle Fraktionen, Reittiere und Haustiere: Tab Sammlung.", "All factions, mounts and pets: Collection tab.")); }

    // ---------------------------------------------------------------- Währungen, PvP
    let cur = s.db.get("currencies").arr();
    if !cur.is_empty() {
        section(ui, t!("Währungen", "Currencies"));
        for c in cur.iter() {
            let max = c.get("max").i();
            ui.label(RichText::new(if max > 0 { format!("{}: {} / {max}", c.get("name").s(), c.get("amount").i()) } else { format!("{}: {}", c.get("name").s(), c.get("amount").i()) }).color(TEXT));
        }
        dim(ui, t!("Angelaufene Untermine-Reals gibt es in Endgame-Dungeons, Pix Xizzix in der Beutebucht tauscht sie gegen Ringe, Umhänge, Gürtel und Schmuck.", "Tarnished Undermine Reals drop in endgame dungeons, Pix Xizzix in Booty Bay trades them for rings, cloaks, belts and trinkets."));
    }
    let pvp = s.db.get("pvp");
    if pvp.get("rank").i() > 0 {
        section(ui, "PvP");
        ui.label(RichText::new(tf!("Rang {} {} · {:.0} % zum nächsten · {} ehrenhafte Siege", "Rank {} {} · {:.0} % to next · {} honorable kills",
            pvp.get("rank").i(), pvp.get("name").s(), pvp.get("progress").n() * 100.0, pvp.get("lifetimeHK").i())).color(TEXT));
    }

    // ---------------------------------------------------------------- Berufe und Legacy-Punkte
    section(ui, t!("Berufe und Legacy-Punkte", "Professions and Legacy points"));
    let crafting = ["Alchemie", "Alchemy", "Schmiedekunst", "Blacksmithing", "Verzauberkunst", "Enchanting", "Ingenieurskunst", "Engineering",
        "Lederverarbeitung", "Leatherworking", "Schneiderei", "Tailoring"];
    let mut any = false;
    for sk in s.db.get("skills").arr().iter().filter(|x| crafting.contains(&x.get("name").s())) {
        any = true;
        let r = sk.get("rank").i();
        ui.horizontal(|ui| {
            super::cell(ui, 150.0, RichText::new(sk.get("name").s()).color(TEXT));
            mini_bar(ui, (r as f32 / 300.0).min(1.0), 160.0, AMBER);
            ui.label(RichText::new(format!("{r}/300")).color(DIM));
            for m in [150, 225, 300] { ui.label(RichText::new(if r >= m { format!("✓{m}") } else { format!("·{m}") }).color(if r >= m { GREEN } else { DIM }).small()); }
        });
    }
    if !any { dim(ui, t!("Kein Herstellungsberuf. Nur Herstellungsberufe geben Legacy-Punkte (bei 150, 225 und 300).", "No crafting profession. Only crafting professions give Legacy points (at 150, 225 and 300).")); }
    else { dim(ui, t!("Je ein Legacy-Punkt bei 150, 225 und 300. Ein Char kann 16 Punkte ausgeben und bis zu 29 sammeln.", "One Legacy point each at 150, 225 and 300. A character can spend 16 points and earn up to 29.")); }

    // ---------------------------------------------------------------- Wöchentlich
    section(ui, t!("Jede Woche", "Every week"));
    dim(ui, t!("Pix Xizzix (Beutebucht): „In Demand - Ancient Elven Curiosities“, die Endbosse der drei Düsterbruch-Flügel. Belohnung: Untermine-Beutel mit 10, 20, 40 oder 100 Gold. Dafür brauchst du den Halbmondschlüssel.",
        "Pix Xizzix (Booty Bay): \"In Demand - Ancient Elven Curiosities\", the last bosses of the three Dire Maul wings. Reward: Undermine Satchel with 10, 20, 40 or 100 gold. You need the Crescent Key."));
    source(ui);

    // ---------------------------------------------------------------- eigene Läufe
    super::next::dungeon_stats_section(ui, s);

    // ---------------------------------------------------------------- alle Chars
    section(ui, &tf!("Alle Charaktere ({})", "All characters ({})", chars.len()));
    if chars.is_empty() { dim(ui, t!("Keine weiteren Chars mit Grollo-Daten gefunden.", "No other characters with Grollo data found.")); return; }
    let total: i64 = chars.iter().map(|c| c.gold).sum();
    egui::Grid::new("chars").num_columns(4).striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
        for c in chars {
            let tint = crate::scene::class_tint(&c.class_token);
            ui.label(RichText::new(format!("{}  ·  {}", c.name, c.realm)).color(Color32::from_rgb((tint[0] * 255.0) as u8, (tint[1] * 255.0) as u8, (tint[2] * 255.0) as u8)));
            ui.label(RichText::new(tf!("Stufe {} {}", "Level {} {}", c.level, c.class)).color(TEXT));
            ui.label(RichText::new(money(c.gold)).color(GOLD));
            ui.label(RichText::new(if c.zone.is_empty() { c.updated.clone() } else { format!("{} · {}", c.zone, c.updated) }).color(DIM).small());
            ui.end_row();
        }
    });
    ui.label(RichText::new(tf!("Zusammen: {}", "Total: {}", money(total))).color(GOLD).strong());
}
