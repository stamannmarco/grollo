//! Tab SAMMLUNG: Ruf aller Fraktionen, Reittiere und Haustiere (kontoweit), mit Suche und 3D-Vorschau.
use super::endgame::{faction_note, standing, standing_color};
use super::{badge, dim, mini_bar, section, DIM, GOLD, GREEN, TEXT};
use bevy_egui::egui;
use egui::{Color32, RichText};
use grollo::lua::Lv;
use grollo::snapdata::SnapData;
use grollo::{t, tf};

const CYAN: Color32 = Color32::from_rgb(90, 200, 230);

fn hit(filter: &str, text: &str) -> bool { filter.is_empty() || text.to_lowercase().contains(&filter.to_lowercase()) }

/// `change`: Wunsch der Oberfläche, die Vorschau zu setzen (Some(Some(..))) oder zu beenden (Some(None))
pub fn tab_collection(ui: &mut egui::Ui, s: &SnapData, filter: &mut String, preview: Option<(u32, bool)>, has_3d: bool, change: &mut Option<Option<(u32, bool)>>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("🔎").color(DIM));
        ui.add(egui::TextEdit::singleline(filter).hint_text(t!("Suchen (Fraktion, Reittier, Haustier)", "Search (faction, mount, pet)")).desired_width(320.0));
        if !filter.is_empty() && ui.small_button("✕").clicked() { filter.clear(); }
    });
    if let Some((d, mount)) = preview {
        ui.horizontal(|ui| {
            badge(ui, t!("Vorschau", "Preview"), CYAN);
            let name = find_name(s, d, mount).unwrap_or_default();
            ui.label(RichText::new(tf!("{name} steht im 3D-Bild neben dir", "{name} is shown next to you in the 3D view")).color(TEXT));
            if ui.small_button(t!("Vorschau beenden", "End preview")).clicked() { *change = Some(None); }
        });
    }
    let f = filter.trim().to_string();

    // ---------------------------------------------------------------- Ruf
    let reps = s.db.get("reputation").arr();
    section(ui, &tf!("Ruf ({} Fraktionen)", "Reputation ({} factions)", reps.len()));
    if reps.is_empty() { dim(ui, t!("Noch keine Rufdaten: im Spiel einmal speichern (ab Addon 0.10).", "No reputation data yet: save once in game (addon 0.10 or newer).")); }
    let exalted = reps.iter().filter(|r| r.get("standing").i() >= 8).count();
    if !reps.is_empty() { dim(ui, &tf!("Ehrfürchtig: {exalted} · Fraktionen mit Gold-Namen sind im Endgame wichtig (Maus drüber)", "Exalted: {exalted} · gold names matter in the endgame (hover)")); }
    let mut group = String::new();
    for r in reps.iter().filter(|r| hit(&f, r.get("name").s()) || hit(&f, r.get("group").s())) {
        let g = r.get("group").s();
        if g != group { group = g.to_string(); if !g.is_empty() { ui.add_space(2.0); ui.label(RichText::new(g).color(DIM).small()); } }
        let (st, min, max, val) = (r.get("standing").i(), r.get("min").n(), r.get("max").n(), r.get("value").n());
        let frac = if max > min { ((val - min) / (max - min)) as f32 } else { 1.0 };
        let note = faction_note(r.get("id").i(), r.get("name").s());
        let resp = ui.horizontal(|ui| {
            super::cell(ui, 200.0, RichText::new(r.get("name").s()).color(if note.is_some() { GOLD } else { TEXT }));
            mini_bar(ui, frac.clamp(0.0, 1.0), 130.0, standing_color(st));
            ui.label(RichText::new(standing(st)).color(standing_color(st)).small());
            if max > min && st < 8 { ui.label(RichText::new(format!("{:.0}/{:.0}", val - min, max - min)).color(DIM).small()); }
            if r.get("war").b() { ui.label(RichText::new(t!("Krieg", "at war")).color(Color32::from_rgb(220, 80, 70)).small()); }
        }).response;
        if let Some(n) = note { resp.on_hover_text(n); }
    }

    // ---------------------------------------------------------------- Reittiere und Haustiere
    let mounts = s.db.get("mounts");
    collection_section(ui, &f, Kind::Mount, &mounts, preview, has_3d, change);
    let pets = s.db.get("companions");
    collection_section(ui, &f, Kind::Pet, &pets, preview, has_3d, change);
}

#[derive(Clone, Copy, PartialEq)]
enum Kind { Mount, Pet }

fn find_name(s: &SnapData, display: u32, mount: bool) -> Option<String> {
    let list = s.db.get(if mount { "mounts" } else { "companions" }).get("have").arr();
    list.iter().find(|e| e.get("display").i() as u32 == display).map(|e| e.get("name").s().to_string())
}

fn collection_section(ui: &mut egui::Ui, f: &str, kind: Kind, data: &Lv, preview: Option<(u32, bool)>, has_3d: bool, change: &mut Option<Option<(u32, bool)>>) {
    let mount = kind == Kind::Mount;
    let mut have: Vec<&Lv> = data.get("have").arr().iter().collect();
    let missing = data.get("missing").arr();
    let total = if mount { data.get("total").i() } else { have.len() as i64 + missing.len() as i64 };
    let owned = if mount { have.len() as i64 } else { data.get("owned").i().max(have.len() as i64) };
    section(ui, &if mount { tf!("Reittiere ({owned} gesammelt)", "Mounts ({owned} collected)") } else { tf!("Haustiere ({owned} gesammelt)", "Pets ({owned} collected)") });
    if data.is_nil() {
        dim(ui, t!("Noch keine Daten: im Spiel einmal speichern (ab Addon 0.10). Grollo liest dafür die Sammlung des Spiels.", "No data yet: save once in game (addon 0.10 or newer). Grollo reads the game's collection for this."));
        return;
    }
    if total > 0 {
        ui.horizontal(|ui| {
            mini_bar(ui, (owned as f32 / total as f32).min(1.0), 240.0, GOLD);
            ui.label(RichText::new(tf!("{owned} von {total}", "{owned} of {total}")).color(DIM));
        });
    }
    // Favoriten zuerst, dann alphabetisch
    have.sort_by(|a, b| b.get("fav").b().cmp(&a.get("fav").b()).then_with(|| a.get("name").s().cmp(b.get("name").s())));
    let shown: Vec<&Lv> = have.iter().copied().filter(|e| hit(f, e.get("name").s()) || hit(f, e.get("custom").s())).collect();
    if shown.is_empty() { dim(ui, if f.is_empty() { t!("Noch nichts gesammelt.", "Nothing collected yet.") } else { t!("Nichts gefunden.", "Nothing found.") }); }
    egui::Grid::new(if mount { "mounts" } else { "pets" }).num_columns(3).spacing([10.0, 2.0]).striped(true).show(ui, |ui| {
        for e in shown {
            let d = e.get("display").i() as u32;
            let name = e.get("name").s();
            let label = match (e.get("fav").b(), e.get("custom").s()) {
                (fav, c) if !c.is_empty() => format!("{}{c} ({name})", if fav { "★ " } else { "" }),
                (fav, _) => format!("{}{name}", if fav { "★ " } else { "" }),
            };
            ui.label(RichText::new(label).color(TEXT));
            if !mount && e.get("level").i() > 0 { ui.label(RichText::new(tf!("Stufe {}", "Level {}", e.get("level").i())).color(DIM).small()); } else { ui.label(""); }
            let active = preview == Some((d, mount));
            if d > 0 && has_3d {
                if ui.selectable_label(active, if active { t!("✓ wird gezeigt", "✓ shown") } else { t!("Ansehen", "View") })
                    .on_hover_text(t!("Im 3D-Bild neben deinem Char zeigen", "Show next to your character in the 3D view")).clicked() {
                    *change = Some(if active { None } else { Some((d, mount)) });
                }
            } else { ui.label(""); }
            ui.end_row();
        }
    });
    // was noch fehlt, mit Fundort laut Spiel
    let miss: Vec<&Lv> = missing.iter().filter(|e| hit(f, e.get("name").s()) || hit(f, e.get("source").s())).collect();
    if !miss.is_empty() {
        egui::CollapsingHeader::new(RichText::new(tf!("Noch nicht gesammelt ({})", "Not collected yet ({})", miss.len())).color(DIM))
            .id_salt(if mount { "miss_m" } else { "miss_p" }).default_open(!f.is_empty()).show(ui, |ui| {
            for e in miss {
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("·").color(DIM));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(e.get("name").s()).color(TEXT));
                        let src = e.get("source").s().trim();
                        if !src.is_empty() { ui.add(egui::Label::new(RichText::new(src.replace('\n', " · ")).color(DIM).small()).wrap()); }
                    });
                });
            }
        });
        if (missing.len() as i64) >= 400 { dim(ui, t!("Liste gekürzt auf 400 Einträge.", "List cut to 400 entries.")); }
    }
    let _ = GREEN;
}
