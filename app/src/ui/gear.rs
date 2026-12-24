//! Tab „Ausrüstung“: Plätze nach Dringlichkeit, Angebote aus dem AH, Suchvorschläge, Verzauberungen
use super::{badge, dim, mini_bar, section, tagged, AMBER, DIM, GOLD, GREEN, QCOL, RED, TEXT};
use bevy_egui::egui;
use egui::RichText;
use grollo::gear::{self, Offer, Row};
use grollo::snapdata::{slot_name, SnapData};
use grollo::{t, tf};

/// Kupfer kurz: „3g 20s“
fn gold(c: i64) -> String {
    match c { 100_000.. => format!("{}g", c / 10000), 10_000.. => format!("{}g {:02}s", c / 10000, c / 100 % 100), 100.. => format!("{}s", c / 100), _ => format!("{c}{}", t!("k", "c")) }
}

/// Name zum Anklicken: landet in der Zwischenablage und lässt sich im AH ins Suchfeld einfügen
fn copy_name(ui: &mut egui::Ui, name: &str, quality: i64) {
    let r = ui.add(egui::Label::new(RichText::new(name).color(QCOL[quality.clamp(0, 7) as usize])).sense(egui::Sense::click()))
        .on_hover_text(t!("Klick kopiert den Namen, im AH mit Strg+V einfügen", "Click to copy the name, paste it into the AH with Ctrl+V")).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.clicked() { ui.ctx().copy_text(name.to_string()); }
}

fn offer(ui: &mut egui::Ui, o: &Offer, level: i64) {
    ui.horizontal_wrapped(|ui| {
        copy_name(ui, &o.name, o.quality);
        if o.price > 0 { ui.label(RichText::new(gold(o.price)).color(if o.affordable { GOLD } else { RED })); }
        if o.level > level { ui.label(RichText::new(tf!("ab Stufe {}", "level {}", o.level)).color(RED).small()); }
        ui.label(RichText::new(&o.why).color(DIM).small());
    });
}

fn row(ui: &mut egui::Ui, r: &Row, level: i64, scanned: bool) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if r.swap { badge(ui, t!("Tauschen", "Replace"), RED); } else if r.pct.is_some_and(|p| p < 85) { badge(ui, t!("Bald", "Soon"), AMBER); }
        else if r.pct.is_none() && r.score < 1.0 { badge(ui, t!("Unklar", "Unrated"), DIM); } else { badge(ui, t!("Passt", "Fine"), GREEN); }
        ui.label(RichText::new(slot_name(r.slot)).color(TEXT).strong());
        if r.name.is_empty() { ui.label(RichText::new(t!("leer", "empty")).color(DIM).italics()); }
        else { ui.label(RichText::new(&r.name).color(QCOL[r.quality.clamp(0, 7) as usize])); ui.label(RichText::new(format!("iLvl {}", r.ilvl)).color(DIM).small()); }
        if let Some(p) = r.pct {
            mini_bar(ui, (p as f32 / 100.0).clamp(0.0, 1.0), 46.0, if r.swap { RED } else if p < 85 { AMBER } else { GREEN });
            ui.label(RichText::new(format!("{p} %")).color(DIM).small()).on_hover_text(t!("So viel bringt dir das Teil, verglichen mit einem gut passenden grünen Teil auf deiner Stufe", "How much this item gives you compared to a well-suited green item at your level"));
        }
    });
    // Einzelheiten gemeinsam eingerückt, damit auch umbrochene Zeilen bündig stehen
    let weak = r.swap || r.pct.is_some_and(|p| p < 85);
    if !r.offers.is_empty() || r.ench.is_some() || (weak && !r.search.is_empty()) {
        ui.horizontal(|ui| { ui.add_space(12.0); ui.vertical(|ui| details(ui, r, level, scanned)); });
    }
}

fn details(ui: &mut egui::Ui, r: &Row, level: i64, scanned: bool) {
    for o in &r.offers { offer(ui, o, level); }
    let search: Vec<&Offer> = r.search.iter().filter(|o| !r.offers.iter().any(|x| x.id == o.id)).collect();
    if !search.is_empty() && (r.swap || r.pct.is_some_and(|p| p < 85)) {
        let title = if scanned && r.offers.is_empty() { t!("Gerade nichts im AH. Halt Ausschau nach:", "Nothing on the AH right now. Look out for:") } else { t!("Danach kannst du suchen:", "Worth searching for:") };
        ui.label(RichText::new(title).color(DIM).small());
        for o in search.into_iter().take(if r.offers.is_empty() { 3 } else { 1 }) { offer(ui, o, level); }
    }
    if let Some(e) = &r.ench {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(if r.swap { t!("Nach dem Tausch drauf:", "Then add:") } else { t!("Drauf damit:", "Add:") }).color(GOLD).small());
            copy_name(ui, &e.name, 1);
            ui.label(RichText::new(&e.effect).color(GREEN).small());
            if !r.enchanted.is_empty() { ui.label(RichText::new(tf!("(jetzt {})", "(now {})", r.enchanted)).color(DIM).small()); }
            if let Some(c) = e.cost.filter(|c| *c > 0) { ui.label(RichText::new(gold(c)).color(GOLD)); }
        });
        if !e.kit {
            let m: Vec<String> = e.mats.iter().map(|(n, c, h)| if *h >= *c { format!("{c}× {n} ✓") } else if *h > 0 { format!("{h}/{c}× {n}") } else { format!("{c}× {n}") }).collect();
            ui.add(egui::Label::new(RichText::new(tf!("Fertig im AH suchen oder Mats zum Verzauberer bringen: {}", "Search the AH for it or bring mats to an enchanter: {}", m.join(", "))).color(DIM).small()).wrap());
        }
    }
}

pub fn tab_gear(ui: &mut egui::Ui, s: &SnapData) {
    section(ui, t!("Was tauschen, was verzaubern", "What to replace, what to enchant"));
    let Some(g) = gear::db() else { dim(ui, t!("Dafür brauche ich die Spieldaten.", "This needs the game data.")); return };
    let p = gear::plan(s, g);
    match p.scan_age {
        None => tagged(ui, "AH", AMBER, t!("Noch keine Angebote da. Geh ins AH, klick oben auf „Grollo: AH scannen“ und danach auf den Minimap-Button.", "No offers yet. Open the AH, click \"Grollo: scan AH\" at the top, then the minimap button.")),
        Some(a) if a > 12 * 3600 => tagged(ui, "AH", AMBER, &tf!("Der AH-Scan ist {} Stunden alt. Scan am besten noch mal.", "The AH scan is {} hours old. Better scan again.", a / 3600)),
        Some(a) => dim(ui, if a < 3600 { tf!("AH-Preise von vor {} Min.", "AH prices from {} min ago", a / 60) } else { tf!("AH-Preise von vor {} Std.", "AH prices from {} h ago", a / 3600) }),
    }
    for r in &p.rows { row(ui, r, s.level(), p.scan_age.is_some()); }
    ui.add_space(10.0);
    dim(ui, tf!("Gewichtung: {}. Geschätzt, du kannst sie in data\\statweights.json ändern. Effekte wie „Chance bei Treffer“ und Benutzen-Effekte bei Schmuck zählen nicht mit.",
        "Weights: {}. Estimates, you can change them in data\\statweights.json. Procs and on-use trinket effects are not counted.", p.note));
}
