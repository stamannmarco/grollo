//! Oberfläche (egui): Kopfzeile mit Charakter und EP, Tabs rechts, Animationsleiste und Funkfenster über der 3D-Ansicht,
//! Einrichtung beim ersten Start, Infofenster.
use crate::{Backend, Char, ANIMS};
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use egui::{Color32, CornerRadius, FontFamily, FontId, RichText, Stroke};
use grollo::lua::Lv;
use grollo::snapdata::{money, rank_num};
use grollo::{t, tf};
mod next;
mod endgame;
mod collection;
use next::{diff_col, tab_next};

// ------------------------------------------------------------------ Farben
pub const GOLD: Color32 = Color32::from_rgb(232, 176, 74);
const GOLD_DIM: Color32 = Color32::from_rgb(140, 106, 44);
pub const AMBER: Color32 = GOLD;
const BG: Color32 = Color32::from_rgb(14, 15, 19);
const SURFACE: Color32 = Color32::from_rgb(22, 24, 30);
const SURFACE2: Color32 = Color32::from_rgb(30, 33, 41);
const BORDER: Color32 = Color32::from_rgb(44, 48, 58);
const TEXT: Color32 = Color32::from_rgb(216, 212, 200);
const DIM: Color32 = Color32::from_rgb(138, 134, 120);
const GREEN: Color32 = Color32::from_rgb(111, 211, 106);
const RED: Color32 = Color32::from_rgb(232, 97, 79);
const CYAN: Color32 = Color32::from_rgb(95, 199, 224);
const VIOLET: Color32 = Color32::from_rgb(176, 128, 255);
const QCOL: [Color32; 8] = [Color32::from_rgb(157, 157, 157), Color32::from_rgb(242, 242, 242), Color32::from_rgb(30, 255, 0), Color32::from_rgb(61, 139, 255),
    Color32::from_rgb(184, 99, 255), Color32::from_rgb(255, 128, 0), Color32::from_rgb(230, 204, 128), Color32::from_rgb(0, 204, 255)];
fn q(v: &Lv) -> Color32 { QCOL[(v.get("quality").i().clamp(0, 7)) as usize] }

/// Klassenfarbe für den Namen (wie im Spiel)
fn class_color(token: &str) -> Color32 {
    match token {
        "WARRIOR" => Color32::from_rgb(199, 156, 110), "PALADIN" => Color32::from_rgb(245, 140, 186), "HUNTER" => Color32::from_rgb(171, 212, 115),
        "ROGUE" => Color32::from_rgb(255, 245, 105), "PRIEST" => Color32::from_rgb(240, 240, 240), "SHAMAN" => Color32::from_rgb(0, 112, 222),
        "MAGE" => Color32::from_rgb(105, 204, 240), "WARLOCK" => Color32::from_rgb(148, 130, 201), "DRUID" => Color32::from_rgb(255, 125, 10),
        _ => GOLD,
    }
}

/// Links für das Infofenster; beim Bauen über Umgebungsvariablen gesetzt (GitHub Actions füllt sie aus)
const REPO_URL: Option<&str> = option_env!("GROLLO_REPO_URL");
const DONATE_URL: Option<&str> = option_env!("GROLLO_DONATE_URL");

#[derive(PartialEq, Clone, Copy)]
pub enum Tab { Uebersicht, Naechstes, Inventar, Talente, Berufe, Zauber, Quests, Karte, Lehrer, Leisten, Verlauf, Aussehen, Endgame, Sammlung }
const TABS: [(Tab, &str, &str); 14] = [(Tab::Uebersicht, "Übersicht", "Overview"), (Tab::Naechstes, "Als Nächstes", "Next up"), (Tab::Inventar, "Inventar", "Inventory"),
    (Tab::Talente, "Talente", "Talents"), (Tab::Berufe, "Berufe", "Professions"), (Tab::Zauber, "Zauber", "Spells"), (Tab::Quests, "Quests", "Quests"),
    (Tab::Karte, "Karte", "Map"), (Tab::Lehrer, "Lehrer", "Trainers"), (Tab::Leisten, "Leisten", "Action bars"), (Tab::Verlauf, "Verlauf", "History"),
    (Tab::Aussehen, "Aussehen", "Appearance"), (Tab::Endgame, "Endgame", "Endgame"), (Tab::Sammlung, "Sammlung", "Collection")];
impl Tab {
    /// Tab aus einem Kurznamen (Testhilfe GROLLO_TAB)
    pub fn from_key(k: &str) -> Tab {
        match k {
            "inventar" => Tab::Inventar, "karte" => Tab::Karte, "talente" => Tab::Talente, "berufe" => Tab::Berufe, "zauber" => Tab::Zauber,
            "quests" => Tab::Quests, "lehrer" => Tab::Lehrer, "leisten" => Tab::Leisten, "verlauf" => Tab::Verlauf, "aussehen" => Tab::Aussehen,
            "naechstes" => Tab::Naechstes, "endgame" => Tab::Endgame, "sammlung" => Tab::Sammlung, _ => Tab::Uebersicht,
        }
    }
}

#[derive(Resource)]
pub struct UiState {
    pub tab: Tab,
    pub fonts_set: bool,
    pub panel_w: f32,
    /// Rechteck für die Porträtkamera im Funkfenster (logische Pixel)
    pub funk_rect: Option<egui::Rect>,
    pub funk_lines: Vec<String>,
    pub funk_idx: usize,
    pub funk_pos: f32,
    pub funk_wait: f32,
    pub funk_min: bool,
    pub talking: bool,
    pub anim_request: Option<u16>,
    pub anims_open: bool,
    pub history: Vec<serde_json::Value>,
    /// Some(Text) solange die Spieldaten laden (oder Fehlertext)
    pub loading: Option<String>,
    /// Einrichtung: eingetippter WoW-Pfad, Meldung, Wunsch nach neuem Laden
    pub setup_path: String,
    pub setup_msg: String,
    pub retry: bool,
    /// (zuletzt geprüft, installierte Addon-Version, mitgelieferte, altes Addon noch da)
    pub addon_ver: Option<(std::time::Instant, Option<String>, Option<String>, bool)>,
    /// vom Nutzer gezogene Breite der Seitenleiste
    pub saved_w: Option<f32>,
    /// Eingabefeld Talent-Import
    pub talent_input: String,
    pub talent_msg: String,
    pub map_sel: Option<u32>,
    pub map_tex: Option<(u32, Result<egui::TextureHandle, String>)>,
    /// wann zuletzt neue Daten aus dem Spiel kamen (kurzer Hinweis oben)
    pub reloaded_at: Option<std::time::Instant>,
    pub about_open: bool,
    /// Sprache im Infofenster umgestellt: Funk-Texte neu bauen
    pub lang_changed: bool,
    /// Kulisse im Infofenster umgestellt: Szene neu aufbauen
    pub scene_changed: bool,
    /// Suchtext im Tab Sammlung
    pub coll_filter: String,
    /// feste Kamera der Szene aus der Charakterauswahl (Ziehen dreht den Char)
    pub scene_cam: bool,
    logo: Option<egui::TextureHandle>,
}
impl Default for UiState {
    fn default() -> Self {
        UiState { tab: Tab::Uebersicht, fonts_set: false, panel_w: 560.0, funk_rect: None, funk_lines: vec![], funk_idx: 0, funk_pos: 1e9, funk_wait: 0.0, funk_min: false,
            talking: false, anim_request: None, anims_open: true, history: vec![], loading: None,
            saved_w: std::fs::read_to_string(ui_file()).ok().and_then(|s| s.trim().strip_prefix("panel=").and_then(|v| v.parse().ok())),
            talent_input: String::new(), talent_msg: String::new(), map_sel: None, map_tex: None, setup_path: String::new(), setup_msg: String::new(),
            retry: false, addon_ver: None, reloaded_at: None, about_open: false, lang_changed: false, scene_changed: false, coll_filter: String::new(), scene_cam: false, logo: None }
    }
}
fn ui_file() -> std::path::PathBuf { grollo::profile::data_dir().join("ui.txt") }
fn save_ui_width(w: f32) { let _ = std::fs::write(ui_file(), format!("panel={w:.0}\n")); }

// ------------------------------------------------------------------ Stil
fn semibold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("semibold".into())) }
fn display(size: f32) -> FontId { FontId::new(size, FontFamily::Name("display".into())) }

fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let add = |fonts: &mut egui::FontDefinitions, name: &str, bytes: &'static [u8]| { fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(bytes))); };
    add(&mut fonts, "inter", include_bytes!("../assets/fonts/Inter-Regular.otf"));
    add(&mut fonts, "inter-semibold", include_bytes!("../assets/fonts/Inter-SemiBold.otf"));
    add(&mut fonts, "cinzel", include_bytes!("../assets/fonts/Cinzel-Bold.ttf"));
    // Inter zuerst, egui's eigene Schriften bleiben als Rückfall für Symbole dahinter
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    // Hack (egui's Monospace) hat Dreiecke und Blockzeichen, die Inter fehlen: als letzter Rückfall
    fonts.families.entry(FontFamily::Proportional).or_default().push("Hack".into());
    fonts.families.entry(FontFamily::Monospace).or_default().push("inter".into());
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut sb = vec!["inter-semibold".to_string()]; sb.extend(fallback.iter().cloned());
    fonts.families.insert(FontFamily::Name("semibold".into()), sb);
    let mut dp = vec!["cinzel".to_string(), "inter-semibold".to_string()]; dp.extend(fallback.iter().cloned());
    fonts.families.insert(FontFamily::Name("display".into()), dp);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = Color32::from_rgb(10, 11, 14);
    v.faint_bg_color = SURFACE;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = CYAN;
    v.selection.bg_fill = GOLD.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, GOLD);
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    for (w, fill, stroke) in [(&mut v.widgets.inactive, SURFACE2, BORDER), (&mut v.widgets.hovered, Color32::from_rgb(44, 40, 30), GOLD_DIM),
                              (&mut v.widgets.active, Color32::from_rgb(58, 50, 32), GOLD), (&mut v.widgets.open, SURFACE2, GOLD_DIM)] {
        w.bg_fill = fill; w.weak_bg_fill = fill; w.bg_stroke = Stroke::new(1.0, stroke); w.corner_radius = CornerRadius::same(5);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(7.0, 5.0);
        s.spacing.button_padding = egui::vec2(9.0, 3.0);
        s.spacing.scroll.bar_width = 8.0;
        for (ts, size) in [(egui::TextStyle::Body, 14.5), (egui::TextStyle::Button, 14.0), (egui::TextStyle::Small, 11.5), (egui::TextStyle::Monospace, 13.5)] {
            if let Some(f) = s.text_styles.get_mut(&ts) { f.size = size; }
        }
    });
}

fn logo(ctx: &egui::Context, st: &mut UiState) -> egui::TextureHandle {
    st.logo.get_or_insert_with(|| {
        let img = image_from_png(include_bytes!("../assets/logo-256.png"));
        ctx.load_texture("grollo-logo", img, egui::TextureOptions::LINEAR)
    }).clone()
}
fn image_from_png(bytes: &[u8]) -> egui::ColorImage {
    let dec = png::Decoder::new(std::io::Cursor::new(bytes));
    let Ok(mut r) = dec.read_info() else { return egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]) };
    let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
    let Ok(info) = r.next_frame(&mut buf) else { return egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]) };
    egui::ColorImage::from_rgba_unmultiplied([info.width as usize, info.height as usize], &buf[..info.buffer_size()])
}

// ------------------------------------------------------------------ Bausteine
fn item_tip(ui: &mut egui::Ui, it: &Lv) {
    ui.label(RichText::new(it.get("name").s()).color(q(it)).font(semibold(15.0)));
    for (i, l) in it.get("tooltip").arr().iter().enumerate() {
        if i == 0 && l.s() == it.get("name").s() { continue; }
        let t = clean(l.s());
        let c = if t.starts_with("Anlegen") || t.starts_with("Benutzen") || t.starts_with("Equip") || t.starts_with("Use") { GREEN }
            else if t.starts_with("Benötigt") || t.starts_with("Requires") { DIM } else { TEXT };
        ui.label(RichText::new(t).color(c));
    }
}
/// WoW-Farbcodes und Symbole aus Tooltip-Zeilen entfernen
fn clean(s: &str) -> String {
    let mut out = String::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '|' && i + 1 < b.len() {
            match b[i + 1] {
                'c' => { i += 10; continue; }
                'r' => { i += 2; continue; }
                'A' | 'T' | 'H' | 'h' => { // |A...|a, |T...|t, Links
                    let end = match b[i + 1] { 'A' => 'a', 'T' => 't', _ => 'h' };
                    let mut j = i + 2; while j + 1 < b.len() && !(b[j] == '|' && b[j + 1] == end) { j += 1; }
                    i = j + 2; continue;
                }
                _ => {}
            }
        }
        out.push(b[i]); i += 1;
    }
    out.replace("  |  ", " · ")
}

/// Etikett: kleines farbiges Schild vor einem Hinweis
fn badge(ui: &mut egui::Ui, text: &str, col: Color32) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(11.0), col);
    let size = galley.size() + egui::vec2(12.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size.x.max(74.0), size.y), egui::Sense::hover());
    ui.painter().rect_filled(rect, 4.0, col.gamma_multiply(0.16));
    ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0, col.gamma_multiply(0.45)), egui::StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, col);
}
/// Hinweis mit Etikett; Folgezeilen laufen unter den Text, nicht unter das Etikett
fn tagged(ui: &mut egui::Ui, tag: &str, col: Color32, text: &str) {
    ui.horizontal_top(|ui| {
        ui.add_space(1.0);
        badge(ui, tag, col);
        ui.add(egui::Label::new(RichText::new(text).color(TEXT)).wrap());
    });
    ui.add_space(1.0);
}
/// Etikett und Farbe zu den Kennungen aus snapdata::hints() und den Tipp-Regeln
fn tag_style(tag: &str) -> (String, Color32) {
    match tag {
        "LEER" => (t!("Ausrüstung", "Gear").into(), RED), "REPARIER" => (t!("Reparatur", "Repair").into(), RED), "ABGEBEN" => (t!("Abgeben", "Turn in").into(), GREEN),
        "TASCHEN" => (t!("Taschen", "Bags").into(), GOLD), "SPLITTER" => (t!("Splitter", "Shards").into(), VIOLET), "LEISTEN" => (t!("Leisten", "Bars").into(), GOLD),
        "LEVEL" => (t!("Stufe", "Level").into(), CYAN), "TALENT" => ("Talent".into(), GOLD), "UPGRADE" => ("Upgrade".into(), GREEN),
        other => {
            // Tipp-Regeln: englisches Etikett, falls bekannt, sonst "DÄMON" -> "Dämon"
            if grollo::i18n::en() {
                let en = match other { "DÄMON" => "Demon", "REITEN" => "Riding", "SPAREN" => "Savings", "SCHLAFSACK" => "Sleeping bag", "KLASSE" => "Class",
                    "WOCHE" => "Weekly", "ONYXIA" => "Onyxia", "LEGACY" => "Legacy",
                    "LEHRER" => "Trainer", "QUESTLOG" => "Quest log", "BERUF" => "Profession", _ => "" };
                if !en.is_empty() { return (en.into(), CYAN); }
            }
            let mut c = other.chars();
            let nice = c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default();
            (nice, CYAN)
        }
    }
}
/// Abschnittsüberschrift: Versalien mit Sperrung, dünne Linie bis zum Rand
fn section(ui: &mut egui::Ui, t: &str) {
    ui.add_space(10.0);
    let mut job = egui::text::LayoutJob::default();
    job.append(&t.to_uppercase(), 0.0, egui::TextFormat { font_id: semibold(12.0), color: GOLD, extra_letter_spacing: 1.2, ..Default::default() });
    let r = ui.label(job);
    let y = r.rect.center().y;
    let x0 = r.rect.right() + 8.0;
    let x1 = ui.max_rect().right();
    if x1 > x0 { ui.painter().hline(x0..=x1, y, Stroke::new(1.0, BORDER)); }
    ui.add_space(3.0);
}
fn dim(ui: &mut egui::Ui, t: impl Into<String>) { ui.add(egui::Label::new(RichText::new(t.into()).color(DIM)).wrap()); }
/// schmaler Balken (z. B. Haltbarkeit, Fortschritt)
fn mini_bar(ui: &mut egui::Ui, frac: f32, w: f32, col: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 6.0), egui::Sense::hover());
    let r = egui::Rect::from_min_size(rect.min + egui::vec2(0.0, (rect.height() - 6.0) / 2.0), egui::vec2(w, 6.0));
    ui.painter().rect_filled(r, 3.0, SURFACE2);
    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(w * frac.clamp(0.0, 1.0), 6.0)), 3.0, col);
}
/// Geld in Gold/Silber/Kupfer-Farben
fn money_rich(ui: &mut egui::Ui, copper: i64) {
    let (g, s, c) = (copper / 10000, (copper / 100) % 100, copper % 100);
    ui.spacing_mut().item_spacing.x = 3.0;
    if g > 0 { ui.label(RichText::new(format!("{g}")).color(TEXT)); ui.label(RichText::new("g").color(Color32::from_rgb(255, 209, 0)).small()); }
    if g > 0 || s > 0 { ui.label(RichText::new(format!("{s}")).color(TEXT)); ui.label(RichText::new("s").color(Color32::from_rgb(199, 199, 207)).small()); }
    ui.label(RichText::new(format!("{c}")).color(TEXT)); ui.label(RichText::new(t!("k", "c")).color(Color32::from_rgb(237, 165, 95)).small());
}
/// EP-Balken mit Erholungsanteil
fn xp_bar(ui: &mut egui::Ui, xp: f64, max: f64, rested: f64) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 18.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 4.0, Color32::from_rgb(10, 11, 14));
    let f = (xp / max).clamp(0.0, 1.0) as f32;
    let fr = ((xp + rested) / max).clamp(0.0, 1.0) as f32;
    if rested > 0.0 { p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * fr, rect.height())), 4.0, Color32::from_rgb(40, 70, 120)); }
    p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * f, rect.height())), 4.0, Color32::from_rgb(138, 92, 196));
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, tf!("{:.0} / {:.0} EP  ·  {:.1} %", "{:.0} / {:.0} XP  ·  {:.1} %", xp, max, xp / max * 100.0), semibold(11.5), Color32::from_rgb(235, 232, 225));
    if rested > 0.0 { resp.on_hover_text(tf!("Erholt: {:.0} EP (doppelte EP für Kills, bis der Vorrat leer ist)", "Rested: {:.0} XP (double XP from kills until it runs out)", rested)); }
}
/// Auf Stufe 60: statt EP der Goldgewinn der letzten sieben Tage
fn max_bar(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 18.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 4.0, Color32::from_rgb(58, 44, 18));
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    let week = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - 7 * 86400;
    let gold: i64 = s.db.get("sessions").arr().iter().filter(|x| x.get("start").i() >= week).map(|x| x.get("money").i() - x.get("money0").i()).sum();
    let txt = tf!("Stufe 60 · Gold in 7 Tagen {}{}", "Level 60 · gold in 7 days {}{}", if gold < 0 { "−" } else { "+" }, money(gold.abs()));
    p.text(rect.center(), egui::Align2::CENTER_CENTER, txt, semibold(11.5), GOLD);
}
/// Linksbündige Zelle fester Breite (lange Namen werden gekürzt)
fn cell(ui: &mut egui::Ui, w: f32, text: RichText) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(w, 16.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(w);
        ui.set_max_width(w);
        ui.add(egui::Label::new(text).truncate())
    }).inner
}
fn hours_minutes(h: f64) -> String { format!("{}:{:02}", h as i64, (h.fract() * 60.0) as i64) }
fn pct(v: f64) -> String { if grollo::i18n::en() { format!("{v:.1} %") } else { format!("{v:.1} %").replace('.', ",") } }

// ------------------------------------------------------------------ Einrichtung (erster Start / Ladefehler)
fn setup_screen(ui: &mut egui::Ui, st: &mut UiState) {
    use grollo::profile;
    ui.add_space(14.0);
    egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(18.0).show(ui, |ui| {
        ui.set_width(640.0);
        ui.label(RichText::new(t!("Einrichtung", "Setup")).font(semibold(17.0)).color(GOLD));
        ui.add_space(6.0);
        let step = |ui: &mut egui::Ui, n: &str, title: &str| { ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 11.0, GOLD.gamma_multiply(0.2));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, n, semibold(12.0), GOLD);
            ui.label(RichText::new(title).font(semibold(14.5)));
        }); };
        // 1. WoW-Ordner
        let found = profile::wow_dir();
        if st.setup_path.is_empty() { st.setup_path = found.as_ref().map(|p| p.display().to_string()).unwrap_or_default(); }
        step(ui, "1", t!("WoW-Ordner wählen", "Choose your WoW folder"));
        ui.horizontal(|ui| {
            ui.add_space(30.0);
            ui.add(egui::TextEdit::singleline(&mut st.setup_path).desired_width(420.0).hint_text(t!(r"z. B. C:\Program Files (x86)\World of Warcraft", r"e.g. C:\Program Files (x86)\World of Warcraft")));
            let p = std::path::PathBuf::from(st.setup_path.trim());
            let ok = profile::is_wow_dir(&p);
            ui.label(RichText::new(if ok { "✓" } else { "✗" }).color(if ok { GREEN } else { RED }).strong());
            if ui.add_enabled(ok, egui::Button::new(t!("Übernehmen", "Apply"))).clicked() {
                profile::config_set("wow", st.setup_path.trim());
                st.setup_msg = t!("WoW-Ordner gespeichert.", "WoW folder saved.").into();
            }
        });
        ui.horizontal(|ui| { ui.add_space(30.0); dim(ui, t!("Der Ordner, in dem _forever_ und Data liegen. Die App liest dort nur, sie ändert nichts am Spiel.", "The folder that contains _forever_ and Data. The app only reads there and never changes the game.")); });
        // 2. Addon
        ui.add_space(8.0);
        step(ui, "2", t!("Addon ins Spiel kopieren", "Copy the addon into the game"));
        let wow = std::path::PathBuf::from(st.setup_path.trim());
        ui.horizontal(|ui| {
            ui.add_space(30.0);
            if profile::is_wow_dir(&wow) {
                let (have, ship) = profile::addon_versions(&wow);
                ui.label(match (&have, &ship) {
                    (Some(h), Some(s)) if h == s => RichText::new(tf!("Grollo-Addon v{h} ist installiert ✓", "Grollo addon v{h} is installed ✓")).color(GREEN),
                    (Some(h), Some(s)) if profile::version_newer(h, s) => RichText::new(tf!("Grollo-Addon v{h} ist installiert ✓ (neuer als das mitgelieferte v{s})", "Grollo addon v{h} is installed ✓ (newer than the included v{s})")).color(GREEN),
                    (Some(h), Some(s)) => RichText::new(tf!("Installiert: v{h}, mitgeliefert: v{s}", "Installed: v{h}, included: v{s}")).color(GOLD),
                    (Some(h), None) => RichText::new(tf!("Installiert: v{h}", "Installed: v{h}")).color(TEXT),
                    (None, _) => RichText::new(t!("Noch nicht installiert", "Not installed yet")).color(TEXT),
                });
                if ship.is_some() && (profile::addon_needs_update(have.as_deref(), ship.as_deref()) || profile::legacy_addon_installed(&wow)) && ui.button(if have.is_some() { t!("Aktualisieren", "Update") } else { t!("Installieren", "Install") }).clicked() {
                    st.setup_msg = profile::install_addon(&wow).unwrap_or_else(|e| tf!("Fehler: {e}", "Error: {e}"));
                }
            } else {
                dim(ui, t!("Geht, sobald der WoW-Ordner stimmt.", "Available once the WoW folder is set."));
            }
        });
        // 3. Spiel
        ui.add_space(8.0);
        step(ui, "3", t!("Im Spiel einmal speichern", "Save once in game"));
        ui.horizontal(|ui| { ui.add_space(30.0); dim(ui, t!("Einloggen, Addon „Grollo“ aktiv lassen und auf den Grollo-Button an der Minimap klicken (oder /grollo speichern). Danach:", "Log in, keep the \"Grollo\" addon enabled and click the Grollo minimap button (or type /grollo save). Then:")); });
        ui.horizontal(|ui| {
            ui.add_space(30.0);
            if ui.add(egui::Button::new(RichText::new(t!("Neu laden", "Reload")).font(semibold(14.0)).color(Color32::BLACK)).fill(GOLD)).clicked() {
                st.retry = true; st.loading = Some(t!("Lade Spieldaten …", "Loading game data …").into());
            }
        });
        if !st.setup_msg.is_empty() { ui.add_space(6.0); ui.horizontal(|ui| { ui.add_space(30.0); dim(ui, st.setup_msg.clone()); }); }
    });
}

/// Infofenster: Version, Links, Hinweise
fn about_window(ctx: &egui::Context, st: &mut UiState) {
    let tex = logo(ctx, st);
    let mut open = st.about_open;
    egui::Window::new(RichText::new(t!("Über Grollo", "About Grollo")).font(semibold(15.0))).open(&mut open).collapsible(false).resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).default_width(440.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::new((tex.id(), egui::vec2(72.0, 72.0))));
                ui.vertical(|ui| {
                    ui.label(RichText::new("GROLLO").font(display(30.0)).color(GOLD));
                    ui.label(RichText::new(tf!("Version {} · Begleiter-App für WoW Forever", "Version {} · Companion app for WoW Forever", env!("CARGO_PKG_VERSION"))).color(DIM));
                });
            });
            ui.add_space(6.0);
            dim(ui, t!("Grollo liest deine WoW-Installation und die Daten des Grollo-Addons nur. Es verändert keine Spieldateien und automatisiert nichts im Spiel.", "Grollo only reads your WoW installation and the data of the Grollo addon. It never changes game files and automates nothing in the game."));
            ui.add_space(6.0);
            // Sprache umschalten (wird in config.txt gemerkt)
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("Sprache", "Language")).color(DIM));
                let mut en = grollo::i18n::en();
                let a = ui.selectable_value(&mut en, false, "Deutsch").clicked();
                let b = ui.selectable_value(&mut en, true, "English").clicked();
                if a || b {
                    grollo::i18n::choose(en);
                    st.lang_changed = true;
                }
            });
            // Kulisse: Szene der Charakterauswahl oder eigene, schlichte Kulisse
            let mut glue = grollo::profile::config_get("scene").as_deref() != Some("0");
            if ui.checkbox(&mut glue, t!("Kulisse wie in der Charakterauswahl", "Character select backdrop")).changed() {
                grollo::profile::config_set("scene", if glue { "1" } else { "0" });
                st.scene_changed = true;
            }
            ui.add_space(4.0);
            if let Some(u) = REPO_URL { ui.hyperlink_to(t!("Projektseite, Updates und Fehlermeldungen", "Project page, updates and bug reports"), u); }
            if let Some(u) = DONATE_URL { ui.hyperlink_to(t!("☕ Die Entwicklung unterstützen", "☕ Support development"), u); }
            ui.add_space(6.0);
            ui.label(RichText::new(t!("Open Source unter MIT-Lizenz. Schriften: Inter und Cinzel (SIL Open Font License).", "Open source under the MIT license. Fonts: Inter and Cinzel (SIL Open Font License).")).color(DIM).small());
            ui.label(RichText::new(t!("World of Warcraft und Blizzard Entertainment sind Marken von Blizzard Entertainment, Inc. Grollo ist ein Fanprojekt und nicht mit Blizzard verbunden.", "World of Warcraft and Blizzard Entertainment are trademarks of Blizzard Entertainment, Inc. Grollo is a fan project and not affiliated with Blizzard.")).color(DIM).small());
        });
    st.about_open = open;
}

// ------------------------------------------------------------------ Hauptsystem
pub fn ui_system(mut contexts: EguiContexts, mut st: ResMut<UiState>, be: Option<NonSendMut<Backend>>, ch: Option<Res<Char>>, time: Res<Time>) -> Result {
    let ctx = contexts.ctx_mut()?;
    // Schriften gelten erst ab dem nächsten Bild: dieses eine Bild leer lassen
    if !st.fonts_set { setup_style(ctx); st.fonts_set = true; ctx.request_repaint(); return Ok(()); }
    let mut barber_change: Option<(u32, u32)> = None;
    let mut switch: Option<usize> = None;
    let mut tryon_change: Option<Option<(String, u32, String)>> = None;
    let mut preview_change: Option<Option<(u32, bool)>> = None;
    if st.about_open { about_window(ctx, &mut st); }
    let Some(mut be) = be else {
        // Ladebildschirm: Kulisse, Kreis und Funken laufen schon, darüber Logo und Status
        st.funk_rect = None;
        let msg = st.loading.clone().unwrap_or_default();
        let err = msg.starts_with("Fehler") || msg.starts_with("Error");
        let tex = logo(ctx, &mut st);
        egui::Area::new("loading".into()).anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, if err { -10.0 } else { -60.0 })).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add(egui::Image::new((tex.id(), egui::vec2(112.0, 112.0))));
                ui.add_space(4.0);
                ui.label(RichText::new("GROLLO").font(display(46.0)).color(GOLD));
                ui.label(RichText::new(t!("Begleiter für WoW Forever", "Companion for WoW Forever")).color(DIM).size(15.0));
                ui.add_space(14.0);
                if err {
                    ui.label(RichText::new(msg.trim_start_matches("Fehler: ").trim_start_matches("Error: ")).color(RED).size(15.0));
                    setup_screen(ui, &mut st);
                } else {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(18.0).color(GOLD));
                        ui.label(RichText::new(&msg).color(TEXT).size(15.0));
                    });
                    ui.label(RichText::new(t!("Spieldaten werden nur gelesen, nichts wird verändert.", "Game data is only read, nothing is changed.")).color(DIM));
                }
                ui.add_space(10.0);
                ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).color(DIM).small());
            });
        });
        ctx.request_repaint();
        return Ok(());
    };
    // Karten-Tab: Bild der gewählten Zone einmal laden und als Textur merken
    if st.tab == Tab::Karte {
        let pos = be.snap.db.get("position");
        let want = st.map_sel.unwrap_or(pos.get("map").i() as u32);
        if want > 0 && st.map_tex.as_ref().map(|t| t.0) != Some(want) {
            let art = be.snap.db.get("questPOI").get(&want.to_string()).get("artID").i() as u32;
            let art = if art > 0 { Some(art) } else if pos.get("map").i() as u32 == want { Some(pos.get("artID").i() as u32) } else { None };
            let tex = be.map_image(want, art).map(|img| ctx.load_texture(format!("map{want}"), egui::ColorImage::from_rgba_unmultiplied([img.w as usize, img.h as usize], &img.px), egui::TextureOptions::LINEAR));
            st.map_tex = Some((want, tex));
        }
    }
    // Addon-Stand alle paar Sekunden prüfen: liegt ein neueres bei als im Spiel installiert? Altes Addon noch da?
    if st.addon_ver.as_ref().is_none_or(|a| a.0.elapsed().as_secs() > 5) {
        let (h, s) = grollo::profile::addon_versions(&be.wow);
        st.addon_ver = Some((std::time::Instant::now(), h, s, grollo::profile::legacy_addon_installed(&be.wow)));
    }
    // nur anbieten, wenn das mitgelieferte Addon neuer ist (oder das alte Vorgänger-Addon noch liegt); nie zurückstufen
    let addon_update = st.addon_ver.as_ref().and_then(|a| match (&a.1, &a.2) {
        (h, Some(s)) if grollo::profile::addon_needs_update(h.as_deref(), Some(s)) || a.3 => Some((h.clone(), s.clone(), a.3)),
        _ => None,
    });
    let mut install_addon = false;
    let mut open_about = false;
    let setup_msg = st.setup_msg.clone();
    let tex = logo(ctx, &mut st);
    let snap = &be.snap;
    let ch_lv = snap.ch();

    // ---------------- rechte Seite
    let mut root = egui::Ui::new(ctx.clone(), "viewport".into(), egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
    // Seitenleiste: an der Kante ziehbar, Breite wird in data\ui.txt gemerkt
    let vw = ctx.viewport_rect().width();
    let want_w = st.saved_w.unwrap_or((vw * 0.42).max(620.0)).clamp(440.0, (vw - 260.0).max(440.0));
    let resp = egui::Panel::right("tabs").default_size(want_w).size_range(440.0..=(vw - 260.0).max(440.0)).resizable(true)
        .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 16, right: 12, top: 12, bottom: 8 }).stroke(Stroke::new(1.0, BORDER)))
        .show(&mut root, |ui| {
        // Kopf: Logo, Name in Klassenfarbe, Stufe/Volk/Klasse, rechts Char-Wechsel und Info
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((tex.id(), egui::vec2(42.0, 42.0))));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(snap.name()).font(display(22.0)).color(class_color(ch_lv.get("classToken").s())));
                ui.label(RichText::new(tf!("Stufe {} · {} · {}", "Level {} · {} · {}", snap.level(), ch_lv.get("race").s(), ch_lv.get("class").s())).color(TEXT));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("ℹ").size(16.0).color(DIM)).frame(false)).on_hover_text(t!("Über Grollo", "About Grollo")).clicked() { open_about = true; }
                // mehrere Chars mit Addon-Daten: umschalten
                if be.chars.len() > 1 {
                    let cur = grollo::profile::current();
                    egui::ComboBox::from_id_salt("char").selected_text(RichText::new(t!("Charakter", "Character")).color(DIM)).show_ui(ui, |ui| {
                        for (i, c) in be.chars.iter().enumerate() {
                            if ui.selectable_label(c.key() == cur, format!("{} ({})", c.name, c.realm)).clicked() && c.key() != cur { switch = Some(i); }
                        }
                    });
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let zone = ch_lv.get("zone").s();
            let sub = ch_lv.get("subzone").s();
            let place = match (zone.is_empty(), sub.is_empty() || sub == zone) { (true, _) => String::new(), (false, true) => zone.to_string(), (false, false) => format!("{zone} · {sub}") };
            // lange Ortsnamen kürzen, sonst drückt die Zeile die Seitenleiste breiter
            if !place.is_empty() { let w = (ui.available_width() - 240.0).max(80.0); cell(ui, w, RichText::new(format!("📍 {place}")).color(DIM)).on_hover_text(&place); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Stand der Daten (Dateizeit): grün aufblinkend, wenn gerade neu geladen
                let fresh = st.reloaded_at.is_some_and(|t| t.elapsed().as_secs_f32() < 4.0);
                let at = snap.mtime.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
                ui.label(RichText::new(if fresh { t!("● neue Daten", "● new data").to_string() } else { tf!("Stand {}", "Data from {}", fmt_time(at)) }).color(if fresh { GREEN } else { DIM }).small())
                    .on_hover_text(t!("Stand der Addon-Daten. Neue Daten kommen, wenn du im Spiel auf den Grollo-Button an der Minimap klickst (lädt die Oberfläche neu) oder dich ausloggst.", "Time of the addon data. New data arrives when you click the Grollo minimap button in game (reloads the interface) or log out."));
                ui.add_space(6.0);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| money_rich(ui, ch_lv.get("moneyCopper").i()));
            });
        });
        if snap.at_max() { max_bar(ui, snap); } else { xp_bar(ui, ch_lv.get("xp").n(), ch_lv.get("xpMax").n().max(1.0), ch_lv.get("restedXP").n()); }
        // Hinweise unter dem Kopf: Addon-Update, Anprobe, fehlende 3D-Daten
        if let Some((have, ship, legacy)) = &addon_update {
            egui::Frame::new().fill(GOLD.gamma_multiply(0.10)).stroke(Stroke::new(1.0, GOLD_DIM)).corner_radius(6).inner_margin(6.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let t = match have {
                        Some(h) if h != ship => tf!("Addon v{ship} liegt bei (im Spiel: v{h})", "Addon v{ship} is included (in game: v{h})"),
                        Some(_) => t!("Altes Addon (Vorgängerversion) liegt noch im Spiel", "The old addon (previous version) is still in the game").to_string(),
                        None if *legacy => t!("Neues Grollo-Addon bereit: ersetzt das alte Addon", "New Grollo addon ready: replaces the old addon").to_string(),
                        None => tf!("Addon v{ship} ist noch nicht im Spiel installiert", "Addon v{ship} is not installed in the game yet"),
                    };
                    ui.label(RichText::new(t).color(GOLD));
                    if ui.small_button(t!("Jetzt installieren", "Install now")).clicked() { install_addon = true; }
                });
            });
        } else if !setup_msg.is_empty() {
            ui.label(RichText::new(&setup_msg).color(DIM).small());
        }
        if let Some((_, _, name)) = &be.tryon {
            ui.horizontal(|ui| {
                badge(ui, t!("Anprobe", "Try-on"), CYAN);
                ui.label(RichText::new(name).color(TEXT));
                if ui.small_button(t!("Ausziehen", "Take off")).clicked() { tryon_change = Some(None); }
            });
        }
        ui.add_space(6.0);
        // Tabs: Text, gewählter Tab gold mit Unterstrich; zwei feste Zeilen, damit nichts ineinanderläuft
        for row in [&TABS[..7], &TABS[7..]] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                for &(t, de, en) in row {
                    let name = t!(de, en);
                    let sel = st.tab == t;
                    let r = ui.add(egui::Label::new(RichText::new(name).font(semibold(13.5)).color(if sel { GOLD } else { DIM })).sense(egui::Sense::click()));
                    if sel { ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 1.5, Stroke::new(2.0, GOLD)); }
                    else if r.hovered() { ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 1.5, Stroke::new(1.0, GOLD_DIM)); }
                    if r.clicked() { st.tab = t; }
                    r.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
            });
            ui.add_space(5.0);
        }
        ui.add_space(2.0);
        ui.separator();
        let mut sa = egui::ScrollArea::vertical().auto_shrink([false, false]);
        // Testhilfe: GROLLO_SCROLL=<px> scrollt den Tab fest an diese Stelle
        if let Some(y) = std::env::var("GROLLO_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) { sa = sa.vertical_scroll_offset(y); }
        sa.show(ui, |ui| {
            ui.set_width(ui.available_width() - 6.0);
            match st.tab {
                Tab::Uebersicht => tab_overview(ui, snap),
                Tab::Inventar => tab_inventory(ui, snap, be.tryon.as_ref().map(|t| t.1), &mut tryon_change),
                Tab::Talente => { let (mut inp, mut msg) = (std::mem::take(&mut st.talent_input), std::mem::take(&mut st.talent_msg)); tab_talents(ui, snap, &mut inp, &mut msg); st.talent_input = inp; st.talent_msg = msg; }
                Tab::Berufe => tab_professions(ui, snap),
                Tab::Zauber => tab_spells(ui, snap),
                Tab::Quests => tab_quests(ui, snap),
                Tab::Karte => { let mut sel = st.map_sel; tab_map(ui, snap, st.map_tex.as_ref(), &mut sel); st.map_sel = sel; }
                Tab::Lehrer => tab_trainers(ui, snap),
                Tab::Leisten => tab_bars(ui, snap),
                Tab::Verlauf => tab_history(ui, snap, &st.history),
                Tab::Aussehen => { barber_change = tab_barber(ui, &be.opts, &be.look.choices); }
                Tab::Naechstes => tab_next(ui, snap),
                Tab::Sammlung => {
                    let mut filter = std::mem::take(&mut st.coll_filter);
                    collection::tab_collection(ui, snap, &mut filter, be.preview, be.gfx_error.is_none(), &mut preview_change);
                    st.coll_filter = filter;
                }
                Tab::Endgame => {
                    let files: Vec<std::path::PathBuf> = be.chars.iter().map(|c| c.file.clone()).collect();
                    endgame::tab_endgame(ui, snap, &grollo::snapdata::summaries(&files));
                }
            }
            ui.add_space(12.0);
        });
    });
    // Breite ab der linken Kante der Leiste (inkl. Rahmen): so bleibt zwischen 3D-Ansicht und Leiste keine Lücke
    st.panel_w = ctx.viewport_rect().right() - resp.response.rect.left();
    // gezogene Breite merken (erst wenn die Maus losgelassen ist)
    if !ctx.input(|i| i.pointer.any_down()) && (st.panel_w - want_w).abs() > 2.0 { st.saved_w = Some(st.panel_w); save_ui_width(st.panel_w); }
    if open_about { st.about_open = true; }
    if st.lang_changed { st.lang_changed = false; st.funk_lines = crate::funk_lines(&be.snap); st.funk_idx = 0; st.funk_pos = 1e9; }
    if st.scene_changed { st.scene_changed = false; be.dirty = true; }
    if let Some((o, c)) = barber_change { be.look.choices.insert(o, c); crate::save_look(&be.look.choices); be.dirty = true; }
    if let Some(t) = tryon_change { be.tryon = t; be.dirty = true; }
    if let Some(p) = preview_change { be.preview = p; be.dirty = true; }
    if install_addon {
        st.setup_msg = match grollo::profile::install_addon(&be.wow) { Ok(m) => tf!("{m}. Ein neu installiertes Addon erkennt WoW erst nach einem Neustart des Spiels, ein Update schon nach dem Neuladen der Oberfläche.", "{m}. WoW only detects a newly installed addon after restarting the game, an update after reloading the interface."), Err(e) => format!("Addon: {e}") };
        st.addon_ver = None;
    }
    if let Some(i) = switch {
        match be.switch_char(i) {
            Ok(()) => { st.funk_lines = crate::funk_lines(&be.snap); st.funk_idx = 0; st.funk_pos = 1e9; st.talent_msg.clear(); st.history = crate::load_history(); st.map_tex = None; st.map_sel = None; }
            Err(e) => st.talent_msg = e,
        }
    }
    let view_w = ctx.viewport_rect().width() - st.panel_w;

    // ---------------- 3D nicht verfügbar
    if let Some(err) = &be.gfx_error {
        egui::Area::new(egui::Id::new("nogfx")).fixed_pos(egui::pos2(view_w / 2.0 - 220.0, ctx.viewport_rect().height() * 0.36)).show(ctx, |ui| {
            egui::Frame::new().fill(SURFACE.gamma_multiply(0.92)).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(440.0);
                ui.label(RichText::new(t!("3D-Ansicht nicht verfügbar", "3D view not available")).font(semibold(15.0)).color(GOLD));
                dim(ui, t!("Die Spieldaten ließen sich nicht lesen. Alles rechts funktioniert trotzdem.", "The game data could not be read. Everything on the right still works."));
                ui.label(RichText::new(err).color(DIM).small());
            });
        });
    }

    // ---------------- Animationsleiste oben links (nur mit 3D-Figur)
    if ch.is_some() { egui::Area::new(egui::Id::new("anims")).anchor(egui::Align2::LEFT_TOP, [12.0, 12.0]).show(ctx, |ui| {
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(14, 15, 19, 215)).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(8.0).show(ui, |ui| {
            let open = st.anims_open;
            if ui.add(egui::Label::new(RichText::new(format!("{} {}", if open { "▾" } else { "▸" }, t!("Animation", "Animation"))).font(semibold(13.0)).color(GOLD)).sense(egui::Sense::click())).clicked() { st.anims_open = !open; }
            if !open { return; }
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width((view_w - 60.0).clamp(240.0, 520.0));
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                let cur = ch.as_ref().map(|c| c.anim).unwrap_or(0);
                for (id, de, en, _) in ANIMS {
                    let name = &t!(*de, *en);
                    if ch.as_ref().map(|c| c.has_anim(*id)).unwrap_or(false) {
                        let sel = cur == *id;
                        let b = egui::Button::new(RichText::new(*name).size(13.0).color(if sel { Color32::BLACK } else { TEXT })).fill(if sel { GOLD } else { SURFACE2 }).corner_radius(10);
                        if ui.add(b).clicked() { st.anim_request = Some(*id); }
                    }
                }
            });
            let hint = if st.scene_cam { t!("Ziehen: Char drehen · Mausrad: näher heran", "Drag: turn character · Wheel: zoom in") }
                       else { t!("Linke Maustaste: drehen · Rechte Maustaste: Höhe · Mausrad: Zoom", "Left mouse: rotate · Right mouse: height · Wheel: zoom") };
            ui.label(RichText::new(hint).color(DIM).size(11.0));
        });
    }); }

    // ---------------- Funkfenster unten links: Porträt + Text
    let dt = time.delta_secs();
    let line = st.funk_lines.get(st.funk_idx).cloned().unwrap_or_default();
    let total = line.chars().count() as f32;
    if !st.funk_min {
        if st.funk_pos < total { st.funk_pos = (st.funk_pos + dt * 34.0).min(total); st.funk_wait = 0.0; } else { st.funk_wait += dt; }
        // kein automatisches Weiterschalten: der Kopf redet nur, wenn man ihn anklickt
    }
    st.talking = !st.funk_min && st.funk_pos < total;
    let mut next = false; let mut toggle = false;
    egui::Area::new(egui::Id::new("funk")).anchor(egui::Align2::LEFT_BOTTOM, [12.0, -12.0]).show(ctx, |ui| {
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(14, 15, 19, 235)).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(10.0).show(ui, |ui| {
            // Breite passt sich dem freien Platz links an (zwischen 380 und 640 px)
            let free = (view_w - 40.0).clamp(380.0, 640.0);
            let pw = 160.0;
            ui.set_width(free);
            ui.horizontal(|ui| {
                let live = if st.talking { GREEN } else { Color32::from_rgb(70, 110, 60) };
                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, live);
                ui.label(RichText::new(t!("Funk", "Radio")).font(display(15.0)).color(GOLD));
                ui.label(RichText::new(format!("· {}", be.snap.name())).color(DIM));
                // Fortschritt als Punkte
                let n = st.funk_lines.len().max(1);
                let dots: String = (0..n.min(14)).map(|i| if i == st.funk_idx { '●' } else { '·' }).collect();
                ui.label(RichText::new(dots).color(DIM));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(if st.funk_min { "▴" } else { "▾" }).size(14.0)).frame(false)).on_hover_text(if st.funk_min { t!("Funk öffnen", "Open radio") } else { t!("Funk einklappen", "Collapse radio") }).clicked() { toggle = true; }
                });
            });
            if st.funk_min { st.funk_rect = None; return; }
            ui.add_space(2.0);
            ui.horizontal_top(|ui| {
                let (rect, presp) = ui.allocate_exact_size(egui::vec2(pw, pw), egui::Sense::click());
                if presp.clicked() { next = true; }
                ui.painter().rect_stroke(rect.expand(2.0), 6.0, Stroke::new(2.0, if st.talking { GREEN.gamma_multiply(0.8) } else { GOLD_DIM }), egui::StrokeKind::Outside);
                if ch.is_some() { st.funk_rect = Some(rect); } else {
                    // keine 3D-Figur: Logo statt Porträt
                    st.funk_rect = None;
                    ui.painter().rect_filled(rect, 6.0, SURFACE);
                    ui.painter().image(tex.id(), rect.shrink(18.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                let shown: String = line.chars().take(st.funk_pos as usize).collect();
                let cursor = if st.funk_pos < total { "▌" } else { "" };
                let (trect, resp) = ui.allocate_exact_size(egui::vec2(free - pw - 12.0, pw), egui::Sense::click());
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(trect.shrink2(egui::vec2(10.0, 4.0))).layout(egui::Layout::top_down(egui::Align::LEFT)));
                child.add(egui::Label::new(RichText::new(format!("{shown}{cursor}")).color(TEXT).size(15.5)).wrap());
                child.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
                    ui.label(RichText::new(if st.funk_pos < total { t!("Klick: ganz zeigen", "Click: show all") } else { t!("Klick: weiter ▸", "Click: next ▸") }).color(DIM).size(11.0));
                });
                if resp.clicked() { next = true; }
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            });
        });
    });
    if toggle { st.funk_min = !st.funk_min; }
    if next { if st.funk_pos < total { st.funk_pos = total; } else if !st.funk_lines.is_empty() { st.funk_idx = (st.funk_idx + 1) % st.funk_lines.len(); st.funk_pos = 0.0; } }
    Ok(())
}

// ------------------------------------------------------------------ Tabs
fn tab_overview(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    section(ui, t!("Hinweise", "Hints"));
    let h = s.hints();
    if h.is_empty() { dim(ui, t!("Nichts zu tun.", "Nothing to do.")); }
    for (k, t) in h { let (label, col) = tag_style(k); tagged(ui, &label, col, &t); }
    let tips = grollo::tips::tips(s);
    if !tips.is_empty() {
        section(ui, t!("Tipps", "Tips"));
        for t in tips {
            let (label, col) = tag_style(&t.tag);
            tagged(ui, &label, if t.urgent { RED } else { col }, &t.text);
            if let Some(src) = t.src { ui.horizontal(|ui| { ui.add_space(86.0); ui.hyperlink_to(RichText::new(format!("↗ {}", src.0)).color(DIM).small(), &src.1); }); }
        }
    }
    section(ui, t!("Ausrüstung", "Equipment"));
    egui::Grid::new("eq").num_columns(4).spacing([10.0, 5.0]).show(ui, |ui| {
        for e in s.db.get("equipment").arr() {
            ui.label(RichText::new(grollo::snapdata::slot_name(e.get("slotId").i())).color(DIM));
            if e.get("empty").b() { ui.label(RichText::new(t!("leer", "empty")).color(DIM).italics()); ui.label(""); ui.label(""); }
            else {
                ui.label(RichText::new(e.get("name").s()).color(q(e))).on_hover_ui(|ui| item_tip(ui, e));
                ui.label(RichText::new(format!("iLvl {}", e.get("ilvl").i())).color(DIM).small());
                match e.get("durability").s().split_once('/').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))) {
                    Some((a, b)) if b > 0.0 => {
                        let f = a / b;
                        let col = if f < 0.3 { RED } else if f < 0.6 { GOLD } else { Color32::from_rgb(90, 150, 90) };
                        ui.horizontal(|ui| { mini_bar(ui, f, 46.0, col); ui.label(RichText::new(format!("{a:.0}/{b:.0}")).color(DIM).small()); }).response.on_hover_text(t!("Haltbarkeit", "Durability"));
                    }
                    _ => { ui.label(""); }
                }
            }
            ui.end_row();
        }
    });
    section(ui, t!("Werte", "Stats"));
    let mut stats: Vec<(u8, &str, bool, f64)> = s.db.get("stats").entries().into_iter()
        .filter_map(|(k, v)| grollo::snapdata::stat_label(k).map(|(o, l, p)| (o, l, p, v.n()))).collect();
    stats.sort_by_key(|x| x.0);
    stats.dedup_by_key(|x| x.0);
    egui::Grid::new("stats").num_columns(4).spacing([12.0, 4.0]).show(ui, |ui| {
        for (i, (_, label, is_pct, v)) in stats.iter().enumerate() {
            ui.label(RichText::new(*label).color(DIM));
            ui.label(RichText::new(if *is_pct { pct(*v) } else { format!("{:.0}", v) }).color(TEXT));
            if i % 2 == 1 { ui.end_row(); }
        }
    });
}

fn item_list(ui: &mut egui::Ui, items: &[&Lv], id: &str, tryon: Option<(Option<u32>, &mut Option<Option<(String, u32, String)>>)>) {
    let mut tryon = tryon;
    egui::Grid::new(id).num_columns(3).spacing([10.0, 4.0]).show(ui, |ui| {
        for it in items {
            ui.label(RichText::new(it.get("name").s()).color(q(it))).on_hover_ui(|ui| item_tip(ui, it));
            let c = it.get("count").i();
            ui.label(RichText::new(if c > 1 { format!("×{c}") } else { String::new() }).color(DIM));
            // anlegbare Teile: im 3D-Bild anprobieren
            let loc = it.get("equipLoc").s();
            match tryon.as_mut() {
                Some((trying, change)) if !loc.is_empty() && !loc.contains("NON_EQUIP") && !loc.contains("BAG") && !loc.contains("AMMO") => {
                    let on = *trying == Some(it.get("id").i() as u32);
                    if ui.small_button(if on { "✓ angezogen" } else { "Anprobieren" }).clicked() {
                        **change = Some(if on { None } else { Some((loc.to_string(), it.get("id").i() as u32, it.get("name").text())) });
                    }
                }
                _ => { ui.label(""); }
            }
            ui.end_row();
        }
    });
}
fn tab_inventory(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData, trying: Option<u32>, change: &mut Option<Option<(String, u32, String)>>) {
    use grollo::items;
    // ---- Upgrades
    let (_, note) = items::weights(s);
    let ups = items::upgrades(s);
    section(ui, &format!("Upgrades ({})", ups.len()));
    if ups.is_empty() { dim(ui, t!("Nichts in Taschen oder Bank ist besser als deine Ausrüstung.", "Nothing in your bags or bank beats your gear.")); }
    for u in ups.iter().take(8) {
        let gain = if u.old > 0.0 { format!("+{:.0} %", (u.new / u.old - 1.0) * 100.0) } else { t!("neu", "new").into() };
        ui.horizontal_top(|ui| {
            // Anprobieren: das Teil im 3D-Bild anziehen (nur Ansicht, im Spiel ändert sich nichts)
            let on = trying == Some(u.id as u32);
            if ui.selectable_label(on, if on { t!("✓ angezogen", "✓ wearing") } else { t!("Anprobieren", "Try on") }).on_hover_text(t!("Im 3D-Bild anziehen, nur Vorschau", "Wear it in the 3D view, preview only")).clicked() {
                *change = Some(if on { None } else { Some((u.loc.clone(), u.id as u32, u.name.clone())) });
            }
            badge(ui, &gain, GREEN);
            ui.add(egui::Label::new(RichText::new(format!("{}  {}  {}{}", u.name, t!("statt", "instead of"), u.vs, if u.level_ok { String::new() } else { t!("  (Stufe zu niedrig)", "  (level too low)").into() }))
                .color(if u.level_ok { QCOL[u.quality.clamp(0, 7) as usize] } else { DIM })).wrap())
                .on_hover_text(tf!("Wertung {:.1} gegen {:.1} · liegt in: {}", "Score {:.1} vs {:.1} · located in: {}", u.new, u.old, u.where_));
        });
        // Begründung: was zählt am neuen Teil, was am alten
        ui.add(egui::Label::new(RichText::new(tf!("   {} ({:.1})  gegen  {} ({:.1})", "   {} ({:.1})  vs  {} ({:.1})",
            u.why_new, u.new, if u.why_old.is_empty() { t!("nichts", "nothing").to_string() } else { u.why_old.clone() }, u.old)).color(DIM).small()).wrap());
    }
    if trying.is_some() && ui.small_button(t!("Anprobe beenden", "End try-on")).clicked() { *change = Some(None); }
    ui.label(RichText::new(tf!("Gewichtung {} ({note}) · Richtwerte, anpassbar in data\\statweights.json", "Weights {} ({note}) · estimates, adjustable in data\\statweights.json", s.ch().get("class").s())).color(DIM).small());

    // ---- Aufräumen
    let c = items::cleanup(s);
    section(ui, &tf!("Aufräumen (Plunder: {})", "Clean up (junk: {})", money(c.junk_total)));
    if c.junk.is_empty() { dim(ui, t!("Kein grauer Plunder in den Taschen.", "No grey junk in your bags.")); }
    else {
        ui.add(egui::Label::new(RichText::new(format!("{}: {}", t!("Beim Händler verkaufen", "Sell at a vendor"), c.junk.iter().map(|j| format!("{} ×{} ({})", j.0, j.1, money(j.2))).collect::<Vec<_>>().join(", "))).color(TEXT)).wrap());
    }
    if !c.unused_mats.is_empty() {
        ui.add(egui::Label::new(RichText::new(format!("{}: {}", t!("Handwerkswaren ohne Rezept bei dir (Bank oder Auktionshaus?)", "Trade goods you have no recipe for (bank or auction house?)"), c.unused_mats.iter().map(|m| format!("{} ×{}", m.0, m.1)).collect::<Vec<_>>().join(", "))).color(Color32::from_rgb(190, 150, 90))).wrap());
    }
    if !c.needed_mats.is_empty() {
        ui.add(egui::Label::new(RichText::new(format!("{}: {}", t!("Behalten (Berufsroute)", "Keep (profession route)"), c.needed_mats.iter().map(|m| format!("{} {}/{}", m.0, m.1, m.2)).collect::<Vec<_>>().join(", "))).color(GREEN)).wrap());
    }

    let (free, slots) = s.bag_free();
    section(ui, &tf!("Taschen ({free} von {slots} frei)", "Bags ({free} of {slots} free)"));
    item_list(ui, &s.bag_items(), "bags", Some((trying, change)));
    let bank_at = s.db.get("bankUpdated").s();
    section(ui, &if bank_at.is_empty() { "Bank".to_string() } else { tf!("Bank (Stand {bank_at})", "Bank (as of {bank_at})") });
    if s.bank_items().is_empty() { dim(ui, t!("Noch keine Bankdaten. Einmal im Spiel die Bank öffnen.", "No bank data yet. Open your bank in game once.")); }
    item_list(ui, &s.bank_items(), "bank", None);
}

fn tab_talents(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData, input: &mut String, msg: &mut String) {
    use grollo::guide;
    let class = s.ch().get("classToken").s().to_lowercase();
    // ---- Import
    section(ui, t!("Build importieren", "Import a build"));
    dim(ui, t!("Build im Talentrechner zusammenklicken (die Reihenfolge der Klicks ist die Reihenfolge der Punkte), Link kopieren und hier einfügen. Der Plan bestimmt dann „Nächster Punkt“ in Übersicht, Funk und „Als Nächstes“.", "Click your build together in the talent calculator (the order of clicks is the order of points), copy the link and paste it here. The plan then drives \"next point\" in Overview, Radio and Next up."));
    ui.horizontal(|ui| {
        ui.hyperlink_to(RichText::new(t!("↗ Warcraft Tavern Talentrechner", "↗ Warcraft Tavern talent calculator")).color(CYAN), format!("https://www.warcrafttavern.com/forever/tools/talent-calculator/{class}/"));
        ui.label(RichText::new(t!("· Guides mit Build-Links: Warcraft Tavern Leveling-Guides", "· Guides with build links: Warcraft Tavern leveling guides")).color(DIM).small());
    });
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(input).hint_text("https://www.warcrafttavern.com/forever/tools/talent-calculator/…#?t=A001…").desired_width(ui.available_width() - 200.0));
        if ui.button(t!("Übernehmen", "Apply")).clicked() {
            match guide::parse_talent_code(input) {
                Some(code) => {
                    let (pts, miss) = guide::decode_talents(s, &code);
                    if pts.is_empty() { *msg = t!("Code erkannt, aber kein Talent passt. Link für eine andere Klasse?", "Code recognized, but no talent matches. Link for another class?").into(); }
                    else {
                        grollo::profile::set_talent_code(Some(&code));
                        *msg = tf!("✓ Plan übernommen: {} Punkte{}", "✓ Plan applied: {} points{}", pts.len(), if miss.is_empty() { String::new() } else { tf!(" ({} Felder unbekannt)", " ({} unknown fields)", miss.len()) });
                        input.clear();
                    }
                }
                None => *msg = t!("Kein Build-Code gefunden. Erwartet: Link mit #?t=… oder der Code selbst (z. B. A0011…).", "No build code found. Expected: a link with #?t=… or the code itself (e.g. A0011…).").into(),
            }
        }
        if grollo::profile::talent_code().is_some() && ui.button(t!("Plan löschen", "Delete plan")).clicked() { grollo::profile::set_talent_code(None); *msg = t!("Eigener Plan gelöscht.", "Custom plan deleted.").into(); }
    });
    if !msg.is_empty() { ui.label(RichText::new(msg.as_str()).color(if msg.starts_with('✓') { GREEN } else { GOLD })); }

    // ---- Plan
    let tq = guide::talent_queue(s);
    section(ui, &if tq.source.is_empty() { "Plan".to_string() } else { format!("Plan · {}", tq.source) });
    let planned: std::collections::HashMap<String, i64> = {
        let mut m = std::collections::HashMap::new();
        if let Some(code) = grollo::profile::talent_code() { for (n, r) in guide::decode_talents(s, &code).0 { m.insert(n, r); } }
        m
    };
    if tq.steps.is_empty() { dim(ui, t!("Nichts offen.", "Nothing pending.")); }
    egui::Grid::new("tplan").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
        for (k, p) in tq.steps.iter().take(12).enumerate() {
            ui.label(RichText::new(if p.level <= s.level() { t!("jetzt", "now").into() } else { tf!("Stufe {}", "Level {}", p.level) }).color(if k == 0 { GOLD } else { DIM }));
            ui.label(RichText::new(format!("{} {}/{}", p.name, p.rank, p.max)).color(if k == 0 { GOLD } else { TEXT })).on_hover_text(&p.desc);
            ui.end_row();
        }
    });
    if !tq.missing.is_empty() { ui.label(RichText::new(tf!("Nicht im Baum gefunden: {}", "Not found in the tree: {}", tq.missing.join(", "))).color(Color32::YELLOW)); }

    // ---- Bäume wie im Spiel: 3 Bäume, Reihen × 4 Spalten
    let nodes: Vec<&Lv> = s.db.path("talents.traits.trees").arr().iter().flat_map(|t| t.get("nodes").arr()).collect();
    let spent: i64 = nodes.iter().map(|n| n.get("activeRank").i()).sum();
    section(ui, &tf!("Talentbäume ({spent} Punkte verteilt)", "Talent trees ({spent} points spent)"));
    let mut xs: Vec<i64> = nodes.iter().map(|n| n.get("posX").i()).collect(); xs.sort(); xs.dedup();
    let mut bases = vec![]; for (i, &x) in xs.iter().enumerate() { if i == 0 || x - xs[i - 1] > 1200 { bases.push(x); } }
    let min_y = nodes.iter().map(|n| n.get("posY").i()).min().unwrap_or(0);
    let cell_w = ((ui.available_width() - 30.0) / 4.0).max(90.0);
    for (ti, &base) in bases.iter().enumerate() {
        let in_tree: Vec<&&Lv> = nodes.iter().filter(|n| bases.iter().rposition(|&b| n.get("posX").i() >= b) == Some(ti)).collect();
        let pts: i64 = in_tree.iter().map(|n| n.get("activeRank").i()).sum();
        ui.add_space(6.0);
        ui.label(RichText::new(tf!("Baum {}  ·  {pts} Punkte", "Tree {}  ·  {pts} points", ti + 1)).font(semibold(13.5)).color(GOLD));
        let rows = in_tree.iter().map(|n| ((n.get("posY").i() - min_y) as f64 / 600.0).round() as i64).max().unwrap_or(0);
        egui::Grid::new(format!("tree{ti}")).num_columns(4).min_col_width(cell_w).max_col_width(cell_w).spacing([4.0, 4.0]).show(ui, |ui| {
            for row in 0..=rows {
                for col in 0..4 {
                    let n = in_tree.iter().find(|n| ((n.get("posY").i() - min_y) as f64 / 600.0).round() as i64 == row && ((n.get("posX").i() - base) as f64 / 600.0).round() as i64 == col);
                    match n {
                        Some(n) => {
                            let e = n.get("entries").idx(0);
                            let (r, m) = (n.get("activeRank").i(), n.get("maxRank").i());
                            let goal = planned.get(e.get("name").s()).copied().unwrap_or(0);
                            let col = if r >= m { GREEN } else if r > 0 { GOLD } else if goal > 0 { CYAN } else if n.get("isAvailable").b() { TEXT } else { DIM };
                            let txt = format!("{r}/{m}{} {}", if goal > r { format!("→{goal}") } else { String::new() }, e.get("name").s());
                            egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, if r > 0 { col.gamma_multiply(0.5) } else { BORDER })).corner_radius(4).inner_margin(4.0).show(ui, |ui| {
                                ui.set_width(cell_w - 10.0);
                                ui.add(egui::Label::new(RichText::new(txt).color(col).small()).truncate()).on_hover_text(format!("{} {r}/{m}{}\n\n{}", e.get("name").s(), if goal > 0 { format!(" (Plan: {goal})") } else { String::new() }, e.get("description").s()));
                            });
                        }
                        None => { ui.label(""); }
                    }
                }
                ui.end_row();
            }
        });
    }
    ui.label(RichText::new(t!("Grün: voll · Gold: angefangen · Blau: im Plan (→ Ziel) · Maus drüber: Beschreibung", "Green: maxed · Gold: started · Blue: in plan (→ goal) · Hover: description")).color(DIM).small());
}

fn tab_professions(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    section(ui, t!("Fertigkeiten", "Skills"));
    for sk in s.db.get("skills").arr() {
        let (r, m) = (sk.get("rank").n(), sk.get("max").n().max(1.0));
        ui.horizontal(|ui| {
            cell(ui, 150.0, RichText::new(sk.get("name").s()).color(TEXT));
            mini_bar(ui, (r / m) as f32, (ui.available_width() - 80.0).max(60.0), if r >= m { GOLD } else { Color32::from_rgb(120, 150, 210) });
            ui.label(RichText::new(format!("{r:.0}/{m:.0}")).color(DIM));
        });
    }
    for (prof, p) in s.db.get("recipes").entries() {
        if prof == "Unbekannt" { continue; }
        let recs = p.get("recipes").arr();
        let learned: Vec<&Lv> = recs.iter().filter(|r| r.get("learned").b()).collect();
        egui::CollapsingHeader::new(RichText::new(tf!("{prof}  ({} gelernt)", "{prof}  ({} learned)", learned.len())).color(GOLD)).id_salt(prof).show(ui, |ui| {
            for r in learned {
                let col = diff_col(r.get("difficulty").i());
                ui.label(RichText::new(r.get("name").s()).color(col));
            }
        });
    }
}

fn tab_spells(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let spells = s.db.get("spells").arr();
    let mut tabs: Vec<&str> = spells.iter().map(|x| x.get("tab").s()).collect(); tabs.dedup();
    for t in tabs {
        section(ui, t);
        egui::Grid::new(format!("sp{t}")).num_columns(2).spacing([12.0, 3.0]).show(ui, |ui| {
            for x in spells.iter().filter(|x| x.get("tab").s() == t) {
                ui.label(RichText::new(x.get("name").s()).color(if x.get("passive").b() { DIM } else { TEXT }));
                ui.label(RichText::new(x.get("rank").s()).color(DIM));
                ui.end_row();
            }
        });
    }
    let pets = s.db.get("pets").entries();
    if !pets.is_empty() {
        section(ui, t!("Begleiter", "Pets"));
        for (fam, p) in pets {
            egui::CollapsingHeader::new(RichText::new(tf!("{fam} „{}“ · Stufe {}", "{fam} \"{}\" · level {}", p.get("name").s(), p.get("level").i())).color(GOLD)).id_salt(fam).show(ui, |ui| {
                for sp in p.get("spells").arr() { ui.label(format!("{} {}", sp.get("name").s(), sp.get("rank").s())); }
            });
        }
    }
}

/// Questfarbe wie im Spiel (Classic-Formel für Grau: bis Stufe 39 Spieler − ⌊Stufe/10⌋ − 5, ab 40 Spieler − ⌊Stufe/5⌋ − 1)
fn quest_color(q: i64, p: i64) -> (Color32, &'static str) {
    let grey = if p <= 5 { 0 } else if p < 40 { p - p / 10 - 5 } else { p - p / 5 - 1 };
    let d = q - p;
    if d >= 5 { (Color32::from_rgb(255, 32, 32), t!("rot", "red")) } else if d >= 3 { (Color32::from_rgb(255, 128, 64), "orange") }
    else if d >= -2 { (Color32::YELLOW, t!("gelb", "yellow")) } else if q > grey { (Color32::from_rgb(64, 191, 64), t!("grün", "green")) } else { (Color32::from_rgb(128, 128, 128), t!("grau", "grey")) }
}

/// Zonenkarte mit eigener Position und Questpunkten (das Addon sammelt sie beim Reisen)
fn tab_map(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData, tex: Option<&(u32, Result<egui::TextureHandle, String>)>, sel: &mut Option<u32>) {
    let pos = s.db.get("position");
    let poi = s.db.get("questPOI");
    if pos.is_nil() && poi.is_nil() {
        section(ui, t!("Karte", "Map"));
        dim(ui, t!("Noch keine Kartendaten. Das Addon speichert deine Position und die Questpunkte der Zone, in der du gerade bist. Einmal im Spiel speichern, dann erscheint hier die Karte.", "No map data yet. The addon stores your position and the quest points of your current zone. Save once in game and the map appears here."));
        return;
    }
    let cur = pos.get("map").i() as u32;
    let shown = sel.unwrap_or(cur);
    // Zonenauswahl: aktuelle Zone + alle, in denen schon Questpunkte gesammelt wurden
    let mut zones: Vec<(u32, String)> = poi.entries().iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.get("name").text()))).collect();
    if cur > 0 && !zones.iter().any(|z| z.0 == cur) { zones.push((cur, pos.get("name").text())); }
    zones.sort_by(|a, b| a.1.cmp(&b.1));
    let name_of = |id: u32| zones.iter().find(|z| z.0 == id).map(|z| z.1.clone()).unwrap_or_else(|| tf!("Karte {id}", "Map {id}"));
    ui.horizontal(|ui| {
        section(ui, &tf!("Karte · {}", "Map · {}", name_of(shown)));
    });
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("zone").selected_text(RichText::new(t!("Zone wählen", "Choose zone")).color(DIM)).show_ui(ui, |ui| {
            for (id, n) in &zones {
                if ui.selectable_label(*id == shown, format!("{n}{}", if *id == cur { t!("  (du bist hier)", "  (you are here)") } else { "" })).clicked() { *sel = if *id == cur { None } else { Some(*id) }; }
            }
        });
    });
    // Questnamen aus dem Log
    let title = |qid: i64| s.db.get("quests").arr().iter().find(|q| q.get("questID").i() == qid).map(|q| (q.get("title").text(), q.get("complete").b()));
    let quests: Vec<(i64, f32, f32)> = poi.get(&shown.to_string()).get("quests").arr().iter()
        .map(|q| (q.get("questID").i(), q.get("x").n() as f32, q.get("y").n() as f32)).filter(|q| title(q.0).is_some()).collect();
    match tex {
        Some((id, Ok(t))) if *id == shown => {
            let w = ui.available_width();
            let size = egui::vec2(w, w * t.size()[1] as f32 / t.size()[0] as f32);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.image(t.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            p.rect_stroke(rect, 4.0, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
            let at = |x: f32, y: f32| rect.min + egui::vec2(x * rect.width(), y * rect.height());
            for (i, (qid, x, y)) in quests.iter().enumerate() {
                let done = title(*qid).map(|t| t.1).unwrap_or(false);
                let c = at(*x, *y);
                p.circle_filled(c, 9.0, if done { Color32::from_rgb(60, 170, 60) } else { Color32::from_rgb(230, 170, 20) });
                p.circle_stroke(c, 9.0, Stroke::new(1.5, Color32::BLACK));
                p.text(c, egui::Align2::CENTER_CENTER, if done { "?".to_string() } else { (i + 1).to_string() }, semibold(12.0), Color32::BLACK);
            }
            if shown == cur && !pos.get("x").is_nil() {
                let c = at(pos.get("x").n() as f32, pos.get("y").n() as f32);
                p.circle_filled(c, 6.0, Color32::from_rgb(90, 200, 255));
                p.circle_stroke(c, 10.0, Stroke::new(2.0, Color32::from_rgb(90, 200, 255)));
            }
        }
        Some((_, Err(e))) => { ui.label(RichText::new(tf!("Karte nicht ladbar: {e}", "Map could not be loaded: {e}")).color(RED)); }
        _ => { dim(ui, t!("Karte wird geladen …", "Loading map …")); }
    }
    ui.label(RichText::new(t!("Blau: du (Stand der letzten Speicherung) · Gelb: Questziel · Grün „?“: fertig, abgeben", "Blue: you (as of the last save) · Yellow: quest objective · Green \"?\": done, turn in")).color(DIM).small());
    if quests.is_empty() {
        dim(ui, t!("Für diese Zone hat das Spiel keine Questpunkte geliefert.", "The game reported no quest points for this zone."));
    } else {
        egui::Grid::new("mapq").num_columns(3).spacing([10.0, 3.0]).show(ui, |ui| {
            for (i, (qid, x, y)) in quests.iter().enumerate() {
                let (t, done) = title(*qid).unwrap();
                ui.label(RichText::new(if done { "?".into() } else { (i + 1).to_string() }).color(if done { GREEN } else { GOLD }).strong());
                ui.label(RichText::new(t).color(if done { GREEN } else { TEXT }));
                ui.label(RichText::new(format!("{:.0}, {:.0}{}", x * 100.0, y * 100.0, if done { t!(" · fertig", " · done") } else { "" })).color(DIM));
                ui.end_row();
            }
        });
    }
    if let Some(t) = poi.get(&shown.to_string()).get("time").n().ne(&0.0).then(|| poi.get(&shown.to_string()).get("time").i()) {
        ui.label(RichText::new(tf!("Questpunkte vom {}", "Quest points from {}", fmt_time(t))).color(DIM).small());
    }
}

fn tab_quests(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let qs = s.db.get("quests").arr();
    let lvl = s.level();
    let done = qs.iter().filter(|q| q.get("complete").b()).count();
    let grey: Vec<&Lv> = qs.iter().filter(|q| !q.get("complete").b() && quest_color(q.get("level").i(), lvl).0 == Color32::from_rgb(128, 128, 128)).collect();
    section(ui, &tf!("Questlog ({} Quests, {done} fertig)", "Quest log ({} quests, {done} done)", qs.len()));
    if done > 0 { tagged(ui, t!("Abgeben", "Turn in"), GREEN, &tf!("{done} fertig: erst abgeben, das bringt sofort EP", "{done} done: turn them in first, that is instant XP")); }
    if !grey.is_empty() {
        tagged(ui, t!("Grau", "Grey"), Color32::from_rgb(150, 150, 150), &tf!("{} Quests sind grau (kaum EP): {}. Abbrechen schafft Platz im Questlog.", "{} quests are grey (hardly any XP): {}. Abandoning them frees up the quest log.", grey.len(), grey.iter().map(|q| q.get("title").text()).collect::<Vec<_>>().join(", ")));
    }
    if qs.len() >= 22 { tagged(ui, t!("Voll", "Full"), RED, &tf!("Questlog sehr voll ({} Quests): graue Quests abbrechen schafft Platz", "Quest log very full ({} quests): abandon grey quests to make room", qs.len())); }
    if qs.iter().any(|q| q.get("zone").is_nil()) { ui.label(RichText::new(t!("Zonen fehlen noch: nach dem nächsten Speichern im Spiel sind die Quests nach Gebiet sortiert.", "Zones missing: after the next save in game, quests are grouped by zone.")).color(DIM).small()); }

    // nach Zone gruppiert, Zone mit den meisten offenen Quests zuerst
    let mut zones: Vec<(String, Vec<&Lv>)> = vec![];
    for q in qs.iter() {
        let z = if q.get("zone").is_nil() { t!("Questlog", "Quest log").to_string() } else { q.get("zone").text() };
        match zones.iter_mut().find(|x| x.0 == z) { Some(x) => x.1.push(q), None => zones.push((z, vec![q])) }
    }
    zones.sort_by_key(|z| -(z.1.len() as i64));
    for (z, mut list) in zones {
        list.sort_by_key(|q| (!q.get("complete").b(), q.get("level").i()));
        let fertig = list.iter().filter(|q| q.get("complete").b()).count();
        ui.add_space(8.0);
        ui.label(RichText::new(format!("{z}  ·  {} Quests{}", list.len(), if fertig > 0 { tf!(", {fertig} fertig", ", {fertig} done") } else { String::new() })).font(semibold(14.0)).color(GOLD));
        for qq in list {
            let fin = qq.get("complete").b();
            let (col, word) = quest_color(qq.get("level").i(), lvl);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("[{}]", qq.get("level").i())).color(col).small());
                let mut title = format!("{}{}", if fin { "✓ " } else { "" }, qq.get("title").s());
                if qq.get("group").i() > 0 { title += &tf!("  (Gruppe {})", "  (group {})", qq.get("group").i()); }
                if qq.get("failed").b() { title += t!("  (fehlgeschlagen)", "  (failed)"); }
                ui.label(RichText::new(title).color(if fin { GREEN } else { col })).on_hover_text(tf!("Schwierigkeit: {word}", "Difficulty: {word}"));
            });
            for o in qq.get("objectives").arr() { ui.label(RichText::new(format!("      · {}", o.text())).color(DIM)); }
        }
    }
}

fn tab_trainers(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let trainers = s.db.get("trainers").entries();
    section(ui, t!("Lehrer", "Trainers"));
    if trainers.is_empty() { dim(ui, t!("Noch keine Lehrerdaten. Im Spiel einmal das Fenster eines Lehrers öffnen.", "No trainer data yet. Open a trainer window in game once.")); }
    for (name, t) in trainers {
        let sv = t.get("services").arr();
        let avail: Vec<&Lv> = sv.iter().filter(|x| x.get("rank").s() == "available").collect();
        egui::CollapsingHeader::new(RichText::new(tf!("{name}  ({} lernbar, Stand {})", "{name}  ({} available, as of {})", avail.len(), t.get("updated").s())).color(if avail.is_empty() { DIM } else { GOLD })).id_salt(name).show(ui, |ui| {
            for x in sv {
                let st = x.get("rank").s();
                let col = match st { "available" => GREEN, "used" => DIM, _ => Color32::from_rgb(170, 130, 80) };
                ui.label(RichText::new(format!("{}  {}  ({})", x.get("name").s(), money(x.get("cost").i()), match st { "available" => t!("lernbar", "available"), "used" => t!("gelernt", "learned"), _ => t!("noch nicht", "not yet") })).color(col));
            }
        });
    }
}

fn tab_bars(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let best = |name: &str| -> i64 { s.db.get("spells").arr().iter().filter(|x| x.get("name").s() == name).map(|x| rank_num(x.get("rank").s())).max().unwrap_or(0) };
    section(ui, t!("Aktionsleisten", "Action bars"));
    egui::Grid::new("bars").num_columns(4).spacing([10.0, 3.0]).striped(true).show(ui, |ui| {
        for a in s.db.get("actionbars").arr() {
            let macro_ = a.get("type").s() == "macro";
            let (name, rank) = if macro_ { (a.get("macroSpell").s(), a.get("macroRank").s()) } else { (a.get("name").s(), a.get("rank").s()) };
            let old = rank_num(rank) > 0 && best(name) > rank_num(rank);
            ui.label(RichText::new(format!("{}", a.get("slot").i())).color(DIM));
            ui.label(RichText::new(a.get("key").text()).color(DIM).small());
            let label = if macro_ { tf!("{} (Makro: {name})", "{} (macro: {name})", a.get("name").s()) } else { name.to_string() };
            let r = ui.label(RichText::new(label).color(if old { RED } else { TEXT }));
            if macro_ { r.on_hover_text(a.get("body").s()); }
            ui.label(RichText::new(if old { tf!("{rank} → Rang {}", "{rank} → rank {}", best(name)) } else { rank.to_string() }).color(if old { RED } else { DIM }));
            ui.end_row();
        }
    });
}

/// Sitzungen: Start beim Einloggen, Ende beim letzten Scan
fn sessions_section(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData) {
    let list = s.db.get("sessions").arr();
    section(ui, &tf!("Sitzungen ({})", "Sessions ({})", list.len()));
    if list.is_empty() { dim(ui, t!("Noch keine Sitzungen. Sie kommen ab dem nächsten Einloggen.", "No sessions yet. They start with your next login.")); return; }
    let gained = |x: &grollo::lua::Lv| s.session_xp(x);
    // auf Maximalstufe zählt Gold statt EP
    let gold_mode = s.at_max();
    let rows: Vec<(i64, f64, i64, i64, Option<f64>, i64)> = list.iter().rev().take(25).map(|x| {
        let (a, b) = (x.get("start").i(), x.get("stop").i());
        (a, ((b - a) as f64 / 3600.0).max(0.0), x.get("level0").i(), x.get("level").i(), gained(x), x.get("money").i() - x.get("money0").i())
    }).collect();
    // Balken: EP pro Stunde je Sitzung (älteste links)
    let rates: Vec<f64> = rows.iter().rev().map(|r| if r.1 > 0.05 { if gold_mode { (r.5 as f64 / 10000.0).max(0.0) / r.1 } else { r.4.unwrap_or(0.0) / r.1 } } else { 0.0 }).collect();
    let maxr = rates.iter().cloned().fold(1.0, f64::max);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(560.0), 80.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 6.0, SURFACE);
    let inner = rect.shrink2(egui::vec2(8.0, 6.0));
    let w = inner.width() / rates.len().max(1) as f32;
    for (i, r) in rates.iter().enumerate() {
        let h = (*r / maxr) as f32 * (inner.height() - 16.0);
        p.rect_filled(egui::Rect::from_min_max(egui::pos2(inner.left() + i as f32 * w + 1.5, inner.bottom() - h), egui::pos2(inner.left() + (i + 1) as f32 * w - 1.5, inner.bottom())), 2.0, GOLD.gamma_multiply(0.8));
    }
    let title = if gold_mode { tf!("Gold pro Stunde je Sitzung · beste {:.0}g", "Gold per hour by session · best {:.0}g", maxr) } else { tf!("EP pro Stunde je Sitzung · beste {:.0}", "XP per hour by session · best {:.0}", maxr) };
    p.text(inner.left_top(), egui::Align2::LEFT_TOP, title, FontId::proportional(11.0), DIM);
    egui::Grid::new("sess").num_columns(5).striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
        let heads = if grollo::i18n::en() { ["Start", "Duration", "Level", "XP (per hour)", "Gold"] } else { ["Beginn", "Dauer", "Stufe", "EP (pro Std.)", "Gold"] };
        for h in heads { ui.label(RichText::new(h).color(DIM).small()); }
        ui.end_row();
        for (start, hours, l0, l1, xp, gold) in &rows {
            ui.label(RichText::new(fmt_time(*start)).color(DIM));
            ui.label(hours_minutes(*hours));
            ui.label(if l1 > l0 { RichText::new(format!("{l0} → {l1}")).color(GREEN) } else { RichText::new(l1.to_string()) });
            ui.label(match xp { Some(x) if *hours > 0.05 => format!("{:.0}  ({:.0}/h)", x, x / hours), Some(x) => format!("{x:.0}"), None => "?".into() });
            ui.label(RichText::new(format!("{}{}", if *gold < 0 { "−" } else { "+" }, money(gold.abs()))).color(if *gold < 0 { RED } else { TEXT }));
            ui.end_row();
        }
    });
    ui.add_space(8.0);
}

fn tab_history(ui: &mut egui::Ui, s: &grollo::snapdata::SnapData, h: &[serde_json::Value]) {
    sessions_section(ui, s);
    section(ui, t!("Verlauf", "History"));
    if h.is_empty() { dim(ui, t!("Noch kein Verlauf. Grollo merkt sich ab jetzt bei jedem neuen Stand Stufe und EP.", "No history yet. From now on Grollo records level and XP with every new save.")); return; }
    // kleine Kurve: Stufe + Anteil EP über die Zeit
    let pts: Vec<(f64, f64)> = h.iter().filter_map(|r| Some((r["t"].as_f64()?, r["level"].as_f64()? + r["xp"].as_f64()? / r["xpMax"].as_f64()?.max(1.0)))).collect();
    if pts.len() >= 2 {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(560.0), 150.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 6.0, SURFACE);
        let inner = rect.shrink(10.0);
        let (t0, t1) = (pts.first().unwrap().0, pts.last().unwrap().0);
        let (l0, l1) = (pts.iter().map(|x| x.1).fold(f64::MAX, f64::min).floor(), pts.iter().map(|x| x.1).fold(f64::MIN, f64::max).ceil());
        let map = |x: (f64, f64)| egui::pos2(inner.left() + ((x.0 - t0) / (t1 - t0).max(1.0)) as f32 * inner.width(), inner.bottom() - ((x.1 - l0) / (l1 - l0).max(0.01)) as f32 * inner.height());
        p.add(egui::Shape::line(pts.iter().map(|x| map(*x)).collect(), Stroke::new(2.0, GOLD)));
        p.text(inner.left_top(), egui::Align2::LEFT_TOP, tf!("Stufe {l1:.0}", "Level {l1:.0}"), FontId::proportional(11.0), DIM);
        p.text(inner.left_bottom(), egui::Align2::LEFT_BOTTOM, tf!("Stufe {l0:.0}", "Level {l0:.0}"), FontId::proportional(11.0), DIM);
    }
    egui::Grid::new("hist").num_columns(4).striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
        for r in h.iter().rev().take(40) {
            let t = r["t"].as_i64().unwrap_or(0) / 1000;
            ui.label(RichText::new(fmt_time(t)).color(DIM));
            ui.label(tf!("Stufe {}", "Level {}", r["level"]));
            ui.label(RichText::new(tf!("{} / {} EP", "{} / {} XP", r["xp"], r["xpMax"])).color(DIM));
            ui.label(r["zone"].as_str().unwrap_or(""));
            ui.end_row();
        }
    });
}

/// Unix-Zeit als Ortszeit (Mitteleuropa, mit Sommerzeit) "TT.MM. hh:mm"
fn fmt_time(unix: i64) -> String {
    let civil = |t: i64| {
        let (days, secs) = (t.div_euclid(86400), t.rem_euclid(86400));
        let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
        (y, m, d, secs)
    };
    // Sommerzeit: letzter Sonntag im März 01:00 UTC bis letzter Sonntag im Oktober 01:00 UTC
    let (y, ..) = civil(unix);
    let last_sunday = |month: i64| -> i64 {
        // Tage seit 1970 für den 31. des Monats, dann zurück bis Sonntag
        let days_from_civil = |y: i64, m: i64, d: i64| { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400;
            let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; era * 146097 + doe - 719468 };
        let d31 = days_from_civil(y, month, 31);
        let weekday = (d31 + 4).rem_euclid(7); // 0 = Sonntag
        (d31 - weekday) * 86400 + 3600
    };
    let offset = if unix >= last_sunday(3) && unix < last_sunday(10) { 7200 } else { 3600 };
    let (_, m, d, secs) = civil(unix + offset);
    format!("{:02}.{:02}. {:02}:{:02}", d, m, secs / 3600, (secs / 60) % 60)
}

fn tab_barber(ui: &mut egui::Ui, opts: &[crate::Opt], choices: &std::collections::HashMap<u32, u32>) -> Option<(u32, u32)> {
    section(ui, t!("Aussehen (wie beim Barbier)", "Appearance (like at the barber)"));
    dim(ui, t!("Am einfachsten: im Spiel einmal auf den Barbierstuhl setzen (ohne etwas zu ändern) und speichern. Das Addon merkt sich dein echtes Aussehen, die App übernimmt es. Oder hier von Hand einstellen.", "Easiest: sit in a barber chair in game once (without changing anything) and save. The addon records your real appearance and the app picks it up. Or set it by hand here."));
    let mut change: Option<(u32, u32)> = None;
    let mut show_helm = choices.get(&grollo::character::HIDE_HELM_KEY) != Some(&1);
    if ui.checkbox(&mut show_helm, RichText::new(t!("Helm anzeigen", "Show helmet")).color(TEXT)).changed() {
        change = Some((grollo::character::HIDE_HELM_KEY, if show_helm { 0 } else { 1 }));
    }
    if opts.is_empty() { dim(ui, t!("Ohne lesbare Spieldaten gibt es keine Barbier-Optionen.", "Without readable game data there are no barber options.")); }
    ui.add_space(4.0);
    egui::Grid::new("barber").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
        for o in opts {
            if o.choices.is_empty() { continue; }
            let cur = choices.get(&o.id).and_then(|c| o.choices.iter().position(|x| x.0 == *c))
                .unwrap_or_else(|| o.choices.iter().position(|x| x.1 != "Glatze" && x.1 != "Bald").unwrap_or(0));
            ui.label(RichText::new(&o.name).color(GOLD));
            if ui.button("◀").clicked() { change = Some((o.id, o.choices[(cur + o.choices.len() - 1) % o.choices.len()].0)); }
            let nm = o.choices.get(cur).map(|c| c.1.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| tf!("Nr. {}", "No. {}", cur + 1));
            ui.label(format!("{nm}  ({}/{})", cur + 1, o.choices.len()));
            if ui.button("▶").clicked() { change = Some((o.id, o.choices[(cur + 1) % o.choices.len()].0)); }
            ui.end_row();
        }
    });
    change
}
