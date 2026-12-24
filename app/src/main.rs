#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Grollo – Begleiter-App für WoW Forever (Rust + Bevy + egui).
//! Links: der Charakter als echtes 3D-Modell aus den Spieldaten (nur lesend) mit Ausrüstung aus den
//! Addon-Daten, Animationen und Klasseneffekten vor einer prozeduralen Kulisse. Rechts: Tabs.
//! Unten links: Funkfenster mit eigenem Porträt-Double des Charakters, das die Hinweise vorliest.
//! Speichert das Spiel die Addon-Daten (Minimap-Button, /reload, Ausloggen), lädt die App automatisch neu.
mod effects;
mod scene;
mod ui;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::Viewport;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::system::NonSendMarker;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy_egui::{input::egui_wants_any_pointer_input, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use grollo::{anim, blp::Rgba, casc::Casc, character, m2, profile, snapdata::SnapData, t, tf};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Animationen fürs Menü: (Animations-ID, Name deutsch, Name englisch, wiederholen)
pub const ANIMS: &[(u16, &str, &str, bool)] = &[
    (0, "Stehen", "Stand", true), (26, "Kampfbereit", "Ready", true), (53, "Zauber wirken", "Cast", false), (54, "Zauber rundum", "Cast omni", false),
    (52, "Zauber halten", "Hold spell", true), (124, "Kanalisieren", "Channel", true), (60, "Reden", "Talk", false), (64, "Ausrufen", "Exclaim", false),
    (65, "Fragen", "Question", false), (70, "Lachen", "Laugh", false), (68, "Jubeln", "Cheer", false), (67, "Winken", "Wave", false),
    (66, "Verbeugen", "Bow", false), (69, "Tanzen", "Dance", true), (74, "Brüllen", "Roar", false), (80, "Applaus", "Applaud", false),
    (82, "Muskeln", "Flex", false), (84, "Zeigen", "Point", false), (73, "Unhöflich", "Rude", false),
];

/// Render-Ebenen: 0 Szene (Charakter, Kulisse), 1 Effekte (nur große Ansicht), 2 Porträt-Double (nur Funk)
const PORTRAIT_LAYER: RenderLayers = RenderLayers::layer(2);
/// Das Porträt-Double steht weit weg von der Szene: Licht und Effekte der Hauptansicht erreichen es nicht
const PORTRAIT_AT: Vec3 = Vec3::new(300.0, 0.0, 0.0);

/// WoW-Modellraum (X vorne, Y links, Z oben) -> Bevy (Y oben, Z zur Kamera)
fn w2b(v: [f32; 3]) -> Vec3 { Vec3::new(v[1], v[2], v[0]) }
fn w2b_mat() -> Mat4 { Mat4::from_cols(Vec4::new(0.0, 0.0, 1.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::W) }

struct Part { mesh: Handle<Mesh>, verts: Vec<u32> }

/// Der Charakter in der großen Ansicht
#[derive(Resource)]
pub struct Char {
    model: Arc<m2::Model>,
    parts: Vec<Part>,
    pub anim: u16,
    seq: usize,
    looping: bool,
    time: f32,
    attached: Vec<(Entity, u16, Vec3)>,
    hand: Option<(u16, Vec3)>,
}
impl Char {
    pub fn has_anim(&self, id: u16) -> bool { anim::find_seq(&self.model, id).is_some() }
    fn play(&mut self, id: u16, looping: bool) {
        if let Some(s) = anim::find_seq(&self.model, id) { self.anim = id; self.seq = s; self.looping = looping; self.time = 0.0; }
    }
}

/// Zweite Instanz desselben Modells nur fürs Funk-Porträt: steht ruhig und spricht, während die große
/// Figur macht, was im Animationsmenü gewählt ist. So reden nie beide gleichzeitig.
#[derive(Resource)]
struct Portrait { model: Arc<m2::Model>, parts: Vec<Part>, attached: Vec<(Entity, u16, Vec3)>, head_bone: Option<usize>, idle: usize, time: f32, talk_time: f32 }

#[derive(Component)] struct CharPart;
/// Wurzel der großen Figur (wird beim Drehen gedreht)
#[derive(Component)] struct CharRoot;
#[derive(Component)] struct MainCam;
#[derive(Component)] struct HeadCam;

pub struct Opt { pub id: u32, pub name: String, pub choices: Vec<(u32, String)> }

/// Spieldaten + Snapshot + Aussehen (NonSend, da casc-lib nicht als threadsicher geprüft ist).
/// Ohne lesbare Spieldaten (casc/db = None) läuft die App weiter, nur ohne 3D-Figur und Karten.
pub struct Backend {
    casc: Option<Casc>,
    db: Option<character::Db>,
    /// warum die 3D-Ansicht fehlt (Spieldaten nicht lesbar)
    pub gfx_error: Option<String>,
    pub snap: SnapData,
    pub look: character::Look,
    pub opts: Vec<Opt>,
    pub dirty: bool,
    geo_override: String,
    last_check: f32,
    /// alle Chars mit Addon-Daten (neuester zuerst) und der WoW-Ordner (leer, wenn unbekannt)
    pub chars: Vec<profile::CharFile>,
    pub wow: PathBuf,
    /// Anprobe: (equipLoc, Item-ID, Name) – wird statt des angelegten Teils gezeigt
    pub tryon: Option<(String, u32, String)>,
    /// Vorschau aus der Sammlung: (Anzeige-ID, Reittier?) statt des Begleiters
    pub preview: Option<(u32, bool)>,
    /// Zonenkarten (erst beim Öffnen des Karten-Tabs geladen)
    map_db: Option<grollo::map::MapDb>,
}

#[derive(Resource)]
struct Orbit { yaw: f32, pitch: f32, dist: f32, target: Vec3, scene: Option<SceneCam>, zoom: f32, char_yaw: f32, char_h: f32, char_scale: f32 }

/// Feste Kamera der Szene (wie in der Charakterauswahl): gedreht wird der Char, nicht die Kamera
#[derive(Clone, Copy)]
struct SceneCam { pos: Vec3, target: Vec3, hfov: f32 }

#[derive(Resource, Default)]
struct Shot { frames: u32, path: Option<String>, tab: Option<String> }

/// Aussehen pro Char: data\chars\<Char-Realm>\look.txt (alte data\look.txt wird beim ersten Mal übernommen)
fn look_file() -> PathBuf {
    let f = profile::char_dir(&profile::current()).join("look.txt");
    let legacy = profile::data_dir().join("look.txt");
    if !f.exists() && legacy.exists() { let _ = std::fs::copy(&legacy, &f); let _ = std::fs::rename(&legacy, legacy.with_extension("txt.alt")); }
    f
}
fn load_look() -> HashMap<u32, u32> {
    std::fs::read_to_string(look_file()).unwrap_or_default().lines()
        .filter_map(|l| { let (a, b) = l.split_once('=')?; Some((a.trim().parse().ok()?, b.trim().parse().ok()?)) }).collect()
}
pub fn save_look(c: &HashMap<u32, u32>) {
    let mut v: Vec<_> = c.iter().collect(); v.sort();
    let _ = std::fs::write(look_file(), v.iter().map(|(a, b)| format!("{a}={b}\n")).collect::<String>());
}

/// Verlauf des aktuellen Chars (Stufe/EP über die Zeit)
pub fn load_history() -> Vec<serde_json::Value> {
    std::fs::read_to_string(profile::history_file(&profile::current())).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}
/// Neuen Stand an den Verlauf hängen, wenn sich Stufe oder EP geändert haben. Zeigt config.txt (history=…) auf eine
/// fremde Datei (z. B. ein eigenes Dashboard), wird dort nur gelesen.
fn record_history(s: &SnapData) {
    if profile::config_get("history").is_some() { return; }
    let ch = s.ch();
    let (level, xp) = (ch.get("level").i(), ch.get("xp").i());
    if level == 0 { return; }
    let f = profile::history_file(&profile::current());
    let last = std::fs::read_to_string(&f).ok().and_then(|t| t.lines().last().and_then(|l| serde_json::from_str::<serde_json::Value>(l).ok()));
    if last.as_ref().is_some_and(|l| l["level"].as_i64() == Some(level) && l["xp"].as_i64() == Some(xp)) { return; }
    let t = s.mtime.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let line = serde_json::json!({ "t": t, "level": level, "xp": xp, "xpMax": ch.get("xpMax").i(), "zone": ch.get("zone").s() });
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&f) { let _ = writeln!(file, "{line}"); }
}

/// ChrRaces-ID aus dem englischen Volksnamen (UnitRace, 2. Rückgabe) oder dem deutschen Anzeigenamen
fn race_id(name: &str) -> Option<u32> {
    Some(match name {
        "Human" | "Mensch" => 1, "Orc" => 2, "Dwarf" | "Zwerg" => 3, "NightElf" | "Nachtelf" => 4, "Scourge" | "Undead" | "Untoter" => 5,
        "Tauren" => 6, "Gnome" | "Gnom" => 7, "Troll" => 8, "BloodElf" | "Blutelf" => 10, "Draenei" => 11, _ => return None,
    })
}

/// Aussehen + Barbier-Optionen für den gerade gewählten Char (Volk/Geschlecht aus dem Snapshot)
fn setup_char(db: Option<&character::Db>, snap: &SnapData) -> Result<(character::Look, Vec<Opt>), String> {
    let mut choices = load_look();
    // Echtes Aussehen vom Barbier (das Addon speichert es beim Barbierbesuch): gewinnt, wenn neuer als look.txt
    let look_mtime = look_file().metadata().and_then(|m| m.modified()).ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
    let game_look = snap.db.get("look");
    if !game_look.get("choices").is_nil() && game_look.get("time").i() > look_mtime {
        for (k, v) in game_look.get("choices").entries() { if let Ok(k) = k.parse::<u32>() { choices.insert(k, v.i() as u32); } }
        info!("Aussehen aus dem Spiel übernommen ({} Optionen)", choices.len());
    }
    if let Ok(s) = std::env::var("GROLLO_CHOICES") { for kv in s.split(',') { if let Some((a, b)) = kv.split_once('=') { if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) { choices.insert(a, b); } } } }
    let ch = snap.ch();
    let race = match ch.get("raceId").i() { 0 => race_id(ch.get("raceFile").s()).or_else(|| race_id(ch.get("race").s())).unwrap_or(2), r => r as u32 };
    let sex = if ch.get("sex").i() == 3 { 1 } else { 0 }; // UnitSex: 2 = männlich, 3 = weiblich
    let Some(db) = db else { return Ok((character::Look { race, sex, choices }, vec![])) };
    let chr = db.chr_model_for(race, sex).ok_or(t!("Modell für Volk/Geschlecht fehlt in den Spieldaten", "Model for race/sex missing in the game data"))?;
    let mut opts: Vec<_> = db.opt.iter().filter(|o| o.u("ChrModelID") == chr).collect();
    opts.sort_by_key(|o| o.i("OrderIndex"));
    let opts = opts.into_iter().map(|o| {
        let mut chs: Vec<_> = db.choice.iter().filter(|x| x.u("ChrCustomizationOptionID") == o.id()).collect();
        chs.sort_by_key(|x| x.i("OrderIndex"));
        Opt { id: o.id(), name: o.s("Name_lang").to_string(), choices: chs.iter().map(|x| (x.id(), x.s("Name_lang").to_string())).collect() }
    }).collect();
    Ok((character::Look { race, sex, choices }, opts))
}

fn load_backend() -> Result<Backend, String> {
    let t = std::time::Instant::now();
    let data = profile::data_dir();
    let snap_override = std::env::var("GROLLO_SNAPSHOT").ok().map(PathBuf::from);
    let wow = profile::wow_dir();
    if wow.is_none() && snap_override.is_none() {
        return Err(t!("WoW nicht gefunden. Trag unten den Ordner ein, in dem _forever_ liegt.", "WoW folder not found. Please enter it below (the folder that contains _forever_).").into());
    }
    // Spieldaten für die 3D-Figur: fehlen sie oder sind sie nicht lesbar, geht es ohne 3D weiter.
    // Testhilfe GROLLO_CASC_DIR: einzelne Spieldateien aus einem Ordner statt aus der Installation.
    let casc_src = wow.clone().or_else(|| std::env::var("GROLLO_CASC_DIR").is_ok().then(|| PathBuf::from(".")));
    let (casc, db, gfx_error) = match &casc_src {
        Some(w) => match Casc::open(w, "wowf", &data.join("community-listfile.csv"), &data.join("casc-cache")) {
            Ok(c) => match character::Db::load(&c, &data.join("dbd")) {
                Ok(d) => (Some(c), Some(d), None),
                Err(e) => (Some(c), None, Some(tf!("Tabellen der Spieldaten nicht lesbar: {e:#}", "Game data tables not readable: {e:#}"))),
            },
            Err(e) => (None, None, Some(tf!("Spieldaten nicht lesbar ({}): {e:#}", "Game data not readable ({}): {e:#}", w.display()))),
        },
        None => (None, None, Some(t!("WoW-Ordner unbekannt", "WoW folder unknown").to_string())),
    };
    if let Some(e) = &gfx_error { warn!("{e}"); }
    if let Some(c) = &casc { if let Err(e) = grollo::gear::init(c, &data.join("dbd")) { warn!("Ausrüstungstipps: {e:#}"); } }
    let chars = wow.as_ref().map(|w| profile::list_chars(w)).unwrap_or_default();
    // gewählter Char: GROLLO_SNAPSHOT, sonst der zuletzt gewählte (config char=…), sonst der zuletzt gespielte
    let pick = snap_override
        .or_else(|| profile::config_get("char").and_then(|k| chars.iter().find(|c| c.key() == k)).map(|c| c.file.clone()))
        .or_else(|| chars.first().map(|c| c.file.clone()))
        .ok_or(t!("Noch nichts aus dem Spiel da. Addon installieren, einloggen und den Grollo-Button an der Minimap klicken.", "No addon data found yet. Install the addon, log in and click the Grollo minimap button once."))?;
    let key = chars.iter().find(|c| c.file == pick).map(|c| c.key()).unwrap_or_else(|| "test".into());
    profile::set_current(&key);
    let snap = SnapData::load(&pick).ok_or(t!("Die Daten aus dem Spiel sind kaputt oder nur halb geschrieben. Speicher im Spiel noch mal.", "Addon data could not be read (file incomplete?). Save once more in game."))?;
    let (look, opts) = setup_char(db.as_ref(), &snap)?;
    record_history(&snap);
    info!("Daten geladen in {:.1}s", t.elapsed().as_secs_f32());
    Ok(Backend { casc, db, gfx_error, snap, look, opts, dirty: true, geo_override: std::env::var("GROLLO_GEO").unwrap_or_default(), last_check: 0.0, chars,
        wow: wow.unwrap_or_default(), map_db: None,
        // Testhilfe: GROLLO_TRYON=INVTYPE_FEET,1234 zieht ein Teil zur Probe an
        preview: std::env::var("GROLLO_PREVIEW").ok().and_then(|v| { let (d, m) = v.split_once(',')?; Some((d.parse().ok()?, m == "1")) }),
        tryon: std::env::var("GROLLO_TRYON").ok().and_then(|v| { let (l, i) = v.split_once(',')?; Some((l.to_string(), i.parse().ok()?, "Test".to_string())) }) })
}

impl Backend {
    /// Zonenkarte als Bild (Kunst-ID vom Addon, sonst über die Karten-ID gesucht)
    pub fn map_image(&mut self, ui_map: u32, art: Option<u32>) -> Result<grollo::blp::Rgba, String> {
        let casc = self.casc.as_ref().ok_or(t!("Spieldaten nicht lesbar", "Game data not readable"))?;
        if self.map_db.is_none() { self.map_db = Some(grollo::map::MapDb::load(casc, &profile::data_dir().join("dbd")).map_err(|e| format!("{e:#}"))?); }
        let m = self.map_db.as_ref().unwrap();
        let art = art.filter(|a| *a > 0).or_else(|| m.art_for(ui_map)).ok_or(t!("keine Karte zu dieser Zone gefunden", "no map found for this zone"))?;
        m.render(casc, art).map_err(|e| format!("{e:#}"))
    }
    /// Anderen Char laden (Snapshot, Aussehen, Talentplan); Spieldaten bleiben
    pub fn switch_char(&mut self, i: usize) -> Result<(), String> {
        let c = self.chars.get(i).cloned().ok_or(t!("Charakter nicht gefunden", "Character not found"))?;
        let snap = SnapData::load(&c.file).ok_or(t!("Addon-Daten konnten nicht gelesen werden", "Addon data could not be read"))?;
        profile::set_current(&c.key());
        profile::config_set("char", &c.key());
        let (look, opts) = setup_char(self.db.as_ref(), &snap)?;
        record_history(&snap);
        self.snap = snap; self.look = look; self.opts = opts; self.dirty = true; self.tryon = None;
        Ok(())
    }
}

/// Was der Funk vorliest: Begrüßung, dann Dringendes, dann die normalen Hinweise
pub fn funk_lines(s: &SnapData) -> Vec<String> {
    let hi = if s.ch().get("faction").s() == "Alliance" { t!("Sei gegrüßt", "Well met") } else { "Lok'tar" };
    let zone = s.ch().get("zone").s();
    let mut v = vec![if zone.is_empty() { tf!("{hi}, {}! Stufe {}.", "{hi}, {}! Level {}.", s.name(), s.level()) } else { tf!("{hi}, {}! Stufe {}, unterwegs in {zone}.", "{hi}, {}! Level {}, out in {zone}.", s.name(), s.level()) }];
    v.extend(grollo::tips::tips(s).into_iter().filter(|t| t.urgent).map(|t| t.text));
    v.extend(s.hints().into_iter().map(|(_, t)| t));
    v
}

/// Testhilfe: GROLLO_FSTEST=1 wechselt ins Vollbild und wieder zurück (wie Alt+Enter hin und her)
fn fs_test(mut n: Local<u32>, mut windows: Query<&mut Window>, mut exit: MessageWriter<AppExit>) {
    if std::env::var("GROLLO_FSTEST").is_err() { return; }
    *n += 1;
    let Ok(mut w) = windows.single_mut() else { return };
    match *n {
        120 | 320 => w.mode = bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current),
        200 | 400 => w.mode = bevy::window::WindowMode::Windowed,
        260 => w.set_minimized(true),
        290 => w.set_minimized(false),
        520 => { eprintln!("FSTEST ok"); exit.write(AppExit::Success); }
        _ => {}
    }
}

/// Alt+Enter / F11: Vollbild umschalten
fn toggle_fullscreen(keys: Res<ButtonInput<KeyCode>>, mut windows: Query<&mut Window>) {
    let alt_enter = keys.just_pressed(KeyCode::Enter) && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight));
    if !(alt_enter || keys.just_pressed(KeyCode::F11)) { return; }
    let Ok(mut w) = windows.single_mut() else { return };
    w.mode = if matches!(w.mode, bevy::window::WindowMode::Windowed) { bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current) } else { bevy::window::WindowMode::Windowed };
}

/// Absturzbericht nach data\crash.log (für Fehlermeldungen auf GitHub)
fn install_crash_log() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let _ = std::fs::write(profile::data_dir().join("crash.log"), format!("Grollo {}\n{info}\n\n{bt}", env!("CARGO_PKG_VERSION")));
        prev(info);
    }));
}

/// Fenster-Symbol (Logo); die exe selbst bekommt es beim Bauen unter Windows (build.rs)
fn set_window_icon(_main_thread: NonSendMarker, mut done: Local<bool>) {
    if *done { return; }
    bevy::winit::WINIT_WINDOWS.with_borrow(|w| {
        if w.windows.is_empty() { return; }
        let png = png::Decoder::new(std::io::Cursor::new(include_bytes!("../assets/icon-64.png").as_slice()));
        let Ok(mut reader) = png.read_info() else { *done = true; return };
        let mut buf = vec![0; reader.output_buffer_size().unwrap_or(64 * 64 * 4)];
        let Ok(info) = reader.next_frame(&mut buf) else { *done = true; return };
        if let Ok(icon) = winit::window::Icon::from_rgba(buf[..info.buffer_size()].to_vec(), info.width, info.height) {
            for win in w.windows.values() { win.set_window_icon(Some(icon.clone())); }
        }
        *done = true;
    });
}

/// Spieldaten laden im Hintergrund, damit das Fenster sofort da ist
struct Loader { rx: std::sync::mpsc::Receiver<Result<Backend, String>>, started: std::time::Instant }

fn spawn_loader() -> Loader {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(load_backend).unwrap_or_else(|_| Err(t!("Absturz beim Laden, Details in data\\crash.log", "Crash while loading, details in data\\crash.log").into()));
        let _ = tx.send(r);
    });
    Loader { rx, started: std::time::Instant::now() }
}

fn poll_loader(world: &mut World) {
    // "neu laden" aus der Einrichtung
    if world.get_non_send::<Loader>().is_none() && world.get_non_send::<Backend>().is_none() && world.resource::<ui::UiState>().retry {
        world.resource_mut::<ui::UiState>().retry = false;
        world.insert_non_send(spawn_loader());
    }
    let Some(loader) = world.get_non_send::<Loader>() else { return };
    let secs = loader.started.elapsed().as_secs_f32();
    match loader.rx.try_recv() {
        Ok(Ok(be)) => {
            world.remove_non_send::<Loader>();
            let name = be.snap.name().to_string();
            {
                let mut st = world.resource_mut::<ui::UiState>();
                st.funk_lines = funk_lines(&be.snap);
                st.loading = None;
                st.history = load_history();
            }
            if let Ok(mut w) = world.query::<&mut Window>().single_mut(world) { w.title = format!("Grollo · {name}"); }
            world.insert_non_send(be);
        }
        Ok(Err(e)) => {
            error!("{e}");
            world.remove_non_send::<Loader>();
            world.resource_mut::<ui::UiState>().loading = Some(tf!("Fehler: {e}", "Error: {e}"));
        }
        Err(_) => { world.resource_mut::<ui::UiState>().loading = Some(tf!("Lade Spieldaten … {secs:.0} s", "Loading game data … {secs:.0} s")); }
    }
}

fn main() {
    install_crash_log();
    grollo::i18n::init(profile::wow_dir().as_deref());
    let loader = spawn_loader();
    let shot = std::env::var("GROLLO_SHOT").ok();
    let mut st = ui::UiState::default();
    st.loading = Some(t!("Lade Spieldaten …", "Loading game data …").into());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: "Grollo".into(), resolution: (1560u32, 960u32).into(), ..default() }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_non_send(loader)
        .insert_resource(st)
        .insert_resource(ClearColor(Color::linear_rgb(scene::HORIZON[0], scene::HORIZON[1], scene::HORIZON[2])))
        .insert_resource(Shot { frames: 0, path: shot, tab: std::env::var("GROLLO_TAB").ok() })
        .insert_resource({
            let c: Vec<f32> = std::env::var("GROLLO_CAM").ok().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
            Orbit { yaw: *c.get(2).unwrap_or(&0.35), pitch: 0.08, dist: *c.first().unwrap_or(&4.9), target: Vec3::new(-0.45, *c.get(1).unwrap_or(&1.15), 0.0), scene: None, zoom: 1.0, char_yaw: 0.0, char_h: 2.0, char_scale: 1.0 }
        })
        .add_systems(Startup, (setup_scene, effects::setup))
        .add_systems(EguiPrimaryContextPass, ui::ui_system)
        .add_systems(First, poll_loader)
        .add_systems(Update, (live_reload, rebuild, rotate_char, animate, animate_portrait, animate_pet, animate_glue, effects::sync_shards, effects::animate, layout_cameras, screenshot).chain())
        .add_systems(Update, (orbit.run_if(not(egui_wants_any_pointer_input)), place_camera).chain())
        .add_systems(Update, (fs_test, toggle_fullscreen, set_window_icon, debug_cam))
        .run();
}

fn to_image(img: &Rgba) -> Image {
    Image::new(Extent3d { width: img.w, height: img.h, depth_or_array_layers: 1 }, TextureDimension::D2, img.px.clone(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// Ein Mesh pro Batch (sichtbares Geoset) mit eigenem Material
fn batch_meshes(model: &m2::Model, skin: &m2::Skin, visible: &dyn Fn(u16) -> bool, tex_for: &mut dyn FnMut(usize) -> Option<Handle<Image>>,
                meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, dynamic: bool) -> Vec<(Part, Handle<StandardMaterial>)> {
    batch_meshes_ex(model, skin, visible, tex_for, meshes, mats, dynamic, false)
}

/// `scene`: Kulisse aus der Charakterauswahl – Farbe/Deckkraft der Batches beachten, kein Nebel
#[allow(clippy::too_many_arguments)]
fn batch_meshes_ex(model: &m2::Model, skin: &m2::Skin, visible: &dyn Fn(u16) -> bool, tex_for: &mut dyn FnMut(usize) -> Option<Handle<Image>>,
                meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, dynamic: bool, scene: bool) -> Vec<(Part, Handle<StandardMaterial>)> {
    let mut out = vec![];
    for (bi, b) in skin.batches.iter().enumerate() {
        let sm = &skin.submeshes[b.submesh as usize];
        if !visible(sm.id) { continue; }
        // Farbe und Deckkraft (Szenen blenden Teile darüber ein und aus)
        let color = if scene && b.color >= 0 { model.colors.get(b.color as usize).copied().unwrap_or([1.0; 4]) } else { [1.0; 4] };
        let weight = if scene { model.weight_lookup.get(b.weight as usize).and_then(|&i| model.tex_weights.get(i as usize)).copied().unwrap_or(1.0) } else { 1.0 };
        let opacity = (color[3] * weight).clamp(0.0, 1.0);
        if opacity < 0.02 { continue; }
        let tex_index = model.texture_lookup.get(b.tex_combo as usize).copied().unwrap_or(0) as usize;
        let Some(tex) = tex_for(tex_index) else { continue };
        let mat = model.materials.get(b.material as usize).cloned().unwrap_or(m2::Material { flags: 0, blend: 0 });
        let mut remap: HashMap<u16, u32> = HashMap::new();
        let (mut verts, mut idx): (Vec<u32>, Vec<u32>) = (vec![], vec![]);
        for k in 0..sm.icount as usize {
            let local = skin.indices[sm.istart as usize + k];
            let n = *remap.entry(local).or_insert_with(|| { verts.push(skin.vertices[local as usize] as u32); verts.len() as u32 - 1 });
            idx.push(n);
        }
        let pos: Vec<[f32; 3]> = verts.iter().map(|&v| w2b(model.vertices[v as usize].pos).into()).collect();
        let nrm: Vec<[f32; 3]> = verts.iter().map(|&v| w2b(model.vertices[v as usize].normal).normalize_or_zero().into()).collect();
        let uv: Vec<[f32; 2]> = verts.iter().map(|&v| model.vertices[v as usize].uv).collect();
        let usage = if dynamic { RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD } else { RenderAssetUsages::RENDER_WORLD };
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, usage)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(idx));
        let mut alpha_mode = match mat.blend { 0 => AlphaMode::Opaque, 1 => AlphaMode::Mask(0.5), 3 | 4 => AlphaMode::Add, 5 | 6 => AlphaMode::Multiply, _ => AlphaMode::Blend };
        if opacity < 0.99 && matches!(alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) { alpha_mode = AlphaMode::Blend; }
        let material = mats.add(StandardMaterial {
            base_color_texture: Some(tex), perceptual_roughness: if scene { 0.95 } else { 0.75 }, reflectance: if scene { 0.1 } else { 0.25 }, alpha_mode,
            base_color: Color::srgba(color[0].clamp(0.0, 1.0), color[1].clamp(0.0, 1.0), color[2].clamp(0.0, 1.0), opacity),
            fog_enabled: !scene,
            // Alle Teile haben denselben Mittelpunkt -> bei gleicher Entfernung sortiert die Engine transparente Teile
            // zufällig um (Flackern). Kleiner Versatz je Batch = feste Reihenfolge wie im Modell.
            depth_bias: if matches!(alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) { 0.0 } else { bi as f32 * 0.001 },
            cull_mode: if mat.flags & 0x4 != 0 { None } else { Some(Face::Back) }, double_sided: mat.flags & 0x4 != 0, unlit: mat.flags & 0x1 != 0,
            ..default()
        });
        out.push((Part { mesh: meshes.add(mesh), verts }, material));
    }
    out
}

/// Charakter bauen und zweimal aufstellen: große Figur (Ebene 0) und Porträt-Double (Ebene 2)
fn spawn_char(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, be: &Backend) -> Option<(Char, Portrait)> {
    let (casc, db) = (be.casc.as_ref()?, be.db.as_ref()?);
    let mut equip = be.snap.equip();
    // Anprobe: Teil aus der Tasche an seinen Platz setzen (Zweihänder räumt die Nebenhand)
    if let Some((loc, item, _)) = &be.tryon {
        let slots: &[u32] = match loc.as_str() {
            "INVTYPE_HEAD" => &[1], "INVTYPE_NECK" => &[2], "INVTYPE_SHOULDER" => &[3], "INVTYPE_BODY" => &[4], "INVTYPE_CHEST" | "INVTYPE_ROBE" => &[5],
            "INVTYPE_WAIST" => &[6], "INVTYPE_LEGS" => &[7], "INVTYPE_FEET" => &[8], "INVTYPE_WRIST" => &[9], "INVTYPE_HAND" => &[10],
            "INVTYPE_FINGER" => &[11], "INVTYPE_TRINKET" => &[13], "INVTYPE_CLOAK" => &[15],
            "INVTYPE_WEAPON" | "INVTYPE_WEAPONMAINHAND" | "INVTYPE_2HWEAPON" | "INVTYPE_STAFF" => &[16],
            "INVTYPE_SHIELD" | "INVTYPE_WEAPONOFFHAND" | "INVTYPE_HOLDABLE" => &[17],
            "INVTYPE_RANGED" | "INVTYPE_RANGEDRIGHT" | "INVTYPE_THROWN" | "INVTYPE_RELIC" => &[18], "INVTYPE_TABARD" => &[19], _ => &[],
        };
        if let Some(&slot) = slots.first() {
            equip.retain(|e| e.slot != slot && !(matches!(loc.as_str(), "INVTYPE_2HWEAPON" | "INVTYPE_STAFF") && e.slot == 17));
            equip.push(character::Equip { slot, item: *item, inv_type: loc.clone() });
        }
    }
    let mut b = match character::build(casc, db, &be.look, &equip) { Ok(b) => b, Err(e) => { error!("Charakter bauen: {e:#}"); return None; } };
    for t in be.geo_override.split(',') {
        if let Some(v) = t.strip_prefix('+').and_then(|v| v.parse().ok()) { b.geosets.insert(v); }
        if let Some(v) = t.strip_prefix('-').and_then(|v| v.parse().ok()) { b.geosets.remove(&v); }
    }
    for l in &b.log { info!("{l}"); }
    let mut img_cache: HashMap<String, Handle<Image>> = HashMap::new();
    let (textures, fixed, model) = (&b.textures, &b.fixed, &b.model);
    let mut tex_for = |i: usize| -> Option<Handle<Image>> {
        let kind = model.textures.get(i)?.kind;
        let (key, img) = if kind == 0 { (format!("f{i}"), fixed.get(&i)?) } else { (format!("k{kind}"), textures.get(&kind)?) };
        Some(img_cache.entry(key).or_insert_with(|| images.add(to_image(img))).clone())
    };
    let vis = |id: u16| b.geosets.contains(&id);
    let portrait_root = commands.spawn((Transform::from_translation(PORTRAIT_AT), Visibility::default(), CharPart)).id();
    let char_root = commands.spawn((Transform::IDENTITY, Visibility::default(), CharPart, CharRoot)).id();
    let (mut keep, mut keep_p) = (vec![], vec![]);
    for (p, m) in batch_meshes(&b.model, &b.skin, &vis, &mut tex_for, meshes, mats, true) {
        let part = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(m.clone()), Transform::IDENTITY)).id();
        commands.entity(char_root).add_child(part);
        // Porträt: eigenes Mesh (wird getrennt verformt), Material und Texturen geteilt
        if let Some(copy) = meshes.get(&p.mesh).cloned() {
            let h = meshes.add(copy);
            let child = commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(m), Transform::IDENTITY, PORTRAIT_LAYER)).id();
            commands.entity(portrait_root).add_child(child);
            keep_p.push(Part { mesh: h, verts: p.verts.clone() });
        }
        keep.push(p);
    }
    let att_of = |id: u32| -> Option<&m2::Attachment> { let ai = *b.model.attachment_lookup.get(id as usize)?; if ai < 0 { None } else { b.model.attachments.get(ai as usize) } };
    let (mut attached, mut attached_p) = (vec![], vec![]);
    for a in &b.attached {
        let Some(att) = att_of(a.attach_id) else { continue };
        let mut cache2: HashMap<usize, Handle<Image>> = HashMap::new();
        let (am, atex) = (&a.model, &a.texture);
        let mut tf = |i: usize| -> Option<Handle<Image>> {
            if let Some(h) = cache2.get(&i) { return Some(h.clone()); }
            let kind = am.textures.get(i)?.kind;
            let img = if kind == 0 { am.texture_fdids.get(i).copied().filter(|&f| f != 0).and_then(|f| casc.read(f).ok()).and_then(|d| grollo::blp::decode(&d).ok()) } else { atex.clone() };
            let h = images.add(to_image(&img?));
            cache2.insert(i, h.clone());
            Some(h)
        };
        let all = |_: u16| true;
        let parent = commands.spawn((Transform::IDENTITY, Visibility::default())).id();
        commands.entity(char_root).add_child(parent);
        let parent_p = commands.spawn((Transform::IDENTITY, Visibility::default())).id();
        commands.entity(portrait_root).add_child(parent_p);
        // angehängte Teile (Schultern, Helm, Waffen) werden nicht verformt: Meshes dürfen beide Instanzen teilen
        for (p, m) in batch_meshes(am, &a.skin, &all, &mut tf, meshes, mats, false) {
            let child = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(m.clone()), Transform::IDENTITY)).id();
            commands.entity(parent).add_child(child);
            let child_p = commands.spawn((Mesh3d(p.mesh), MeshMaterial3d(m), Transform::IDENTITY, PORTRAIT_LAYER)).id();
            commands.entity(parent_p).add_child(child_p);
        }
        attached.push((parent, att.bone, Vec3::from(att.pos)));
        attached_p.push((parent_p, att.bone, Vec3::from(att.pos)));
    }
    let head_bone = b.model.bones.iter().position(|x| x.key_id == 6);
    // Glut an der linken Hand (Punkt 2), die rechte hält die Waffe
    let hand = att_of(2).or_else(|| att_of(1)).map(|a| (a.bone, Vec3::from(a.pos)));
    let model = Arc::new(b.model);
    let idle = anim::find_seq(&model, 0).unwrap_or(0);
    let mut c = Char { model: model.clone(), parts: keep, anim: 0, seq: 0, looping: true, time: 0.0, attached, hand };
    c.play(0, true);
    Some((c, Portrait { model, parts: keep_p, attached: attached_p, head_bone, idle, time: 0.0, talk_time: 0.0 }))
}

// ------------------------------------------------------------------ Kulisse aus der Charakterauswahl (je Volk)
#[derive(Component)] struct GluePart;
#[derive(Resource)]
struct Glue { fdid: u32, model: m2::Model, parts: Vec<Part>, seq: usize, time: f32, animated: bool, xf: Transform }

/// Was die Szene für Kamera und Begleiter vorgibt (schon in Bevy-Koordinaten, Char steht im Ursprung und blickt nach +Z)
struct GlueView { cam_pos: Vec3, cam_target: Vec3, hfov: f32, far: f32, pet: Option<Vec3> }

/// Szene der Charakterauswahl für das Volk des Chars aus der lokalen Installation laden.
/// Liefert die Szene, ihre Kamera und die Höhe des Bodens an der Stelle des Begleiters.
fn spawn_glue(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, be: &Backend) -> Option<(Glue, GlueView)> {
    let casc = be.casc.as_ref()?;
    let env = std::env::var("GROLLO_GLUE").ok();
    if env.as_deref() == Some("0") || profile::config_get("scene").as_deref() == Some("0") { return None; }
    let fdid = glue_fdid(be)?;
    let _ = env;
    let file = casc.read(fdid).map_err(|e| warn!("Kulisse {fdid}: {e:#}")).ok()?;
    let model = character::load_model_with_anims(casc, &file).map_err(|e| warn!("Kulisse {fdid}: {e:#}")).ok()?;
    let skin = m2::Skin::parse(&casc.read(*model.skin_fdids.first()?).ok()?).ok()?;
    let cam = model.cameras.first()?.clone();
    let mut cache: HashMap<usize, Option<Handle<Image>>> = HashMap::new();
    let mut tf = |i: usize| -> Option<Handle<Image>> {
        cache.entry(i).or_insert_with(|| {
            let kind = model.textures.get(i)?.kind;
            if kind != 0 { return None; }
            let fd = model.texture_fdids.get(i).copied().filter(|&f| f != 0)?;
            let img = casc.read(fd).ok().and_then(|d| grollo::blp::decode(&d).ok())?;
            Some(images.add(to_image(&img)))
        }).clone()
    };
    let all = |_: u16| true;
    // bewegt sich etwas (Wolken, Fahnen, Wasser)? Dann jeden Frame verformen, sonst einmal
    let animated = model.bones.iter().any(|b| b.trans.per_seq.iter().chain(b.scale.per_seq.iter()).any(|(t, _)| t.len() > 1) || b.rot.per_seq.iter().any(|(t, _)| t.len() > 1));
    let built = batch_meshes_ex(&model, &skin, &all, &mut tf, meshes, mats, true, true);
    let parts: Vec<Part> = built.iter().map(|(p, _)| Part { mesh: p.mesh.clone(), verts: p.verts.clone() }).collect();
    let seq = model.sequences.iter().position(|s| s.id == 0).unwrap_or(0);
    let bm = anim::bone_matrices(&model, seq, 0, &model.global_loops);
    skin_parts(&model, &bm, &parts, meshes);
    // Platz des Chars: Anbringungspunkt 0 der Szene, Punkt 1 ist der zweite Platz (dort steht der Begleiter).
    // Die Szene wird so verschoben und gedreht, dass der Char im Ursprung steht und die Kamera vor ihm (+Z).
    let att = |id: u32| -> Option<Vec3> {
        let ai = *model.attachment_lookup.get(id as usize)?;
        let a = model.attachments.get(usize::try_from(ai).ok()?)?;
        let m = bm.get(a.bone as usize).copied().unwrap_or(Mat4::IDENTITY);
        Some(w2b(m.transform_point3(Vec3::from(a.pos)).into()))
    };
    let (spot, pet_spot) = (att(0), att(1));
    let mut g = Glue { fdid, model, parts, seq, time: 0.0, animated, xf: Transform::IDENTITY };
    let a = match spot {
        Some(a) => a,
        // ohne Anbringungspunkt: Ursprung, Boden darunter auf Höhe 0
        None => Vec3::new(0.0, ground_height(meshes, &g, 0.0, 0.0).unwrap_or(0.0), 0.0),
    };
    let (cp, ct) = (w2b(cam.pos), w2b(cam.target));
    let rel = cp - a;
    let rot = Quat::from_rotation_y(-rel.x.atan2(rel.z));
    g.xf = Transform { translation: -(rot * a), rotation: rot, scale: Vec3::ONE };
    let to_local = |p: Vec3| rot * (p - a);
    // Begleiter: genau auf Punkt 1 (dort steht in der Szene der Boden)
    let pet = pet_spot.map(to_local);
    for (p, m) in built { commands.spawn((Mesh3d(p.mesh), MeshMaterial3d(m), g.xf, GluePart)); }
    info!("Kulisse {fdid}: {} Teile, {} Knochen{}, Platz {:?}, Begleiter {:?}", g.parts.len(), g.model.bones.len(), if animated { ", bewegt" } else { "" }, spot, pet);
    for l in &g.model.lights { info!("Kulissen-Licht: Art {} Umgebung {:?} Licht {:?}", l.kind, l.ambient, l.diffuse); }
    // Öffnungswinkel der Szene gilt waagerecht (die alten Szenen sind für 4:3 gebaut); umgerechnet wird je nach Fenstergröße in orbit()
    let view = GlueView { cam_pos: to_local(cp), cam_target: to_local(ct), hfov: cam.fov.clamp(0.3, 2.4), far: cam.far, pet };
    for (i, c) in g.model.cameras.iter().enumerate() { info!("Kulissen-Kamera {i}: Pos {:?} Ziel {:?} fov {:.2} (lokal {:?} -> {:?})", c.pos, c.target, c.fov, to_local(w2b(c.pos)), to_local(w2b(c.target))); }
    Some((g, view))
}

/// Welche Szene zum Char gehört (None: eigene Kulisse). GROLLO_GLUE=<id>|0 oder config scene=0 zum Testen/Abschalten
fn glue_fdid(be: &Backend) -> Option<u32> {
    let env = std::env::var("GROLLO_GLUE").ok();
    if env.as_deref() == Some("0") || profile::config_get("scene").as_deref() == Some("0") || be.casc.is_none() { return None; }
    env.and_then(|v| v.parse().ok()).or_else(|| scene::glue_for_race(be.look.race))
}

/// Höhe des Bodens der Szene unter einem Punkt (Bevy-Koordinaten), für Begleiter und Effekte
fn ground_height(meshes: &Assets<Mesh>, glue: &Glue, x: f32, z: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for p in &glue.parts {
        let Some(mesh) = meshes.get(&p.mesh) else { continue };
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
        let Some(Indices::U32(idx)) = mesh.indices() else { continue };
        let tp = |i: u32| glue.xf.transform_point(Vec3::from(pos[i as usize]));
        for t in idx.chunks_exact(3) {
            let (a, b, c) = (tp(t[0]), tp(t[1]), tp(t[2]));
            // Schwerpunktkoordinaten in der XZ-Ebene
            let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
            if d.abs() < 1e-6 { continue; }
            let w1 = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
            let w2 = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
            let w3 = 1.0 - w1 - w2;
            if w1 < 0.0 || w2 < 0.0 || w3 < 0.0 { continue; }
            let y = a.y * w1 + b.y * w2 + c.y * w3;
            // höchste Fläche knapp unter Hüfthöhe: Boden, nicht Dach oder Himmel
            if y < 0.9 && best.is_none_or(|bb| y > bb) { best = Some(y); }
        }
    }
    best
}

fn animate_glue(time: Res<Time>, glue: Option<ResMut<Glue>>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(mut g) = glue else { return };
    if !g.animated { return; }
    let dur = g.model.sequences.get(g.seq).map(|s| s.duration.max(1)).unwrap_or(1) as f32;
    g.time = (g.time + time.delta_secs() * 1000.0) % dur;
    let mats = anim::bone_matrices(&g.model, g.seq, g.time as u32, &g.model.global_loops);
    skin_parts(&g.model, &mats, &g.parts, &mut meshes);
}

// ------------------------------------------------------------------ Dämon neben dem Char (Hexenmeister)
#[derive(Component)] struct PetPart;
#[derive(Resource)]
struct Pet { model: m2::Model, parts: Vec<Part>, seq: usize, time: f32 }

/// Begleiter-Familie (UnitCreatureFamily, deutsch oder englisch) -> (Modell aus den Spieldaten, gewünschte Höhe neben dem Char)
fn pet_model(family: &str) -> Option<(u32, f32)> {
    Some(match family {
        // Hexenmeister
        "Wichtel" | "Imp" => (1098889, 0.95),
        "Leerwandler" | "Voidwalker" => (1410363, 2.0),
        "Sukkubus" | "Succubus" => (1380189, 2.0),
        "Inkubus" | "Incubus" => (4292136, 2.0),
        "Teufelsjäger" | "Felhunter" => (1108873, 1.3),
        // Jäger: ein typisches Modell je Tierfamilie (das echte Fell des eigenen Tiers kennt das Spiel-API nicht)
        "Wolf" => (126487, 1.0),
        "Katze" | "Cat" => (123162, 0.95),
        "Bär" | "Bear" => (1266661, 1.5),
        "Eber" | "Boar" => (3978441, 0.95),
        "Raptor" => (1043712, 1.5),
        "Krebs" | "Crab" => (1516641, 0.8),
        "Krokilisk" | "Crocolisk" => (123324, 0.6),
        "Gorilla" => (1716212, 1.6),
        "Spinne" | "Spider" => (3095173, 0.9),
        "Skorpid" | "Scorpid" => (125815, 0.8),
        "Schildkröte" | "Turtle" => (126281, 0.8),
        "Weitschreiter" | "Tallstrider" => (2323979, 2.0),
        "Fledermaus" | "Bat" => (804504, 1.0),
        "Hyäne" | "Hyena" => (1519595, 1.0),
        "Eule" | "Owl" => (1135153, 1.0),
        "Aasvogel" | "Carrion Bird" => (123137, 1.0),
        "Windnatter" | "Wind Serpent" => (1661930, 1.2),
        _ => return None,
    })
}

/// Gerade beschworener (zuletzt gesehener) Begleiter laut Addon
fn active_pet(s: &SnapData) -> Option<String> {
    // nur Klassen mit festem Begleiter
    if !matches!(s.ch().get("classToken").s(), "WARLOCK" | "HUNTER") { return None; }
    let a = s.db.get("activePet").s();
    if !a.is_empty() { return Some(a.to_string()); }
    // ältere Addon-Version: der zuletzt aktualisierte Eintrag
    s.db.get("pets").entries().into_iter().max_by(|a, b| a.1.get("updated").s().cmp(b.1.get("updated").s())).map(|(k, _)| k.to_string())
}

fn spawn_pet(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, be: &Backend, at: Option<Vec3>) -> Option<Pet> {
    let (casc, db) = (be.casc.as_ref()?, be.db.as_ref()?);
    // Vorschau aus der Sammlung (Reittier oder Haustier) hat Vorrang vor dem Begleiter
    let (fdid, want, preset, family, at) = match be.preview {
        Some((display, mount)) => {
            let (fdid, tex, _) = db.creature_by_display(display)?;
            // ohne Szene etwas weiter weg, damit Reittiere nicht in den Char ragen
            let at = Some(at.unwrap_or(if mount { Vec3::new(-2.0, 0.0, -1.0) } else { Vec3::new(-1.3, 0.0, -0.6) }));
            (fdid, if mount { 2.1 } else { 0.7 }, Some(tex), format!("Vorschau {display}"), at)
        }
        None => {
            let family = active_pet(&be.snap)?;
            let (fdid, want) = pet_model(&family)?;
            (fdid, want, None, family, at)
        }
    };
    let file = casc.read(fdid).ok()?;
    let model = character::load_model_with_anims(casc, &file).map_err(|e| warn!("Begleiter {family}: {e:#}")).ok()?;
    let mut skin = m2::Skin::parse(&casc.read(*model.skin_fdids.first()?).ok()?).ok()?;
    // Lose Teile ausblenden: Teilmeshes, die nur an einem freien Wurzelknochen hängen (nicht Knochen 0).
    // Beim HD-Leerwandler sind das zwei Armschienen-Kopien, die im Spiel per Transparenz-Animation
    // unsichtbar sind (die rechne ich nicht nach) – sonst schweben sie hinter ihm in der Luft.
    for sm in skin.submeshes.iter_mut() {
        let mut bones = std::collections::HashSet::new();
        for k in 0..sm.icount as usize {
            let v = &model.vertices[skin.vertices[skin.indices[sm.istart as usize + k] as usize] as usize];
            for i in 0..4 { if v.weights[i] > 0 { bones.insert(v.bones[i] as usize); } }
        }
        if bones.len() == 1 {
            let b = *bones.iter().next().unwrap();
            if b != 0 && model.bones.get(b).is_some_and(|x| x.parent < 0) { sm.id = 9999; }
        }
    }
    let tex = match preset { Some(t) => t, None => db.creature_textures(fdid).map(|x| x.0).unwrap_or_default() };
    // Größe: auf eine glaubwürdige Höhe neben dem Char bringen (Modelle sind unterschiedlich groß gebaut)
    let h = skin.submeshes.iter().filter(|sm| sm.id != 9999).flat_map(|sm| (0..sm.icount as usize).map(move |k| sm.istart as usize + k))
        .map(|i| model.vertices[skin.vertices[skin.indices[i] as usize] as usize].pos[2]).fold(0.0f32, f32::max).max(0.1);
    let scale = want / h;
    let mut cache: HashMap<usize, Handle<Image>> = HashMap::new();
    let mut tf = |i: usize| -> Option<Handle<Image>> {
        if let Some(h) = cache.get(&i) { return Some(h.clone()); }
        let kind = model.textures.get(i)?.kind;
        let fd = match kind { 0 => model.texture_fdids.get(i).copied().unwrap_or(0), 11..=13 => tex.get((kind - 11) as usize).copied().unwrap_or(0), _ => 0 };
        let img = casc.read(fd).ok().and_then(|d| grollo::blp::decode(&d).ok())?;
        let h = images.add(to_image(&img));
        cache.insert(i, h.clone());
        Some(h)
    };
    // nur Grundgeosets (x00/x01), sonst stehen alle Varianten übereinander
    let vis = |id: u16| id == 0 || id % 100 == 1;
    let root = commands.spawn((Transform::from_translation(at.unwrap_or(Vec3::new(-1.3, 0.0, -0.6))).with_rotation(Quat::from_rotation_y(0.55)).with_scale(Vec3::splat(scale)), Visibility::default(), PetPart, CharPart)).id();
    let mut parts = vec![];
    for (p, m) in batch_meshes(&model, &skin, &vis, &mut tf, meshes, mats, true) {
        let child = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(m), Transform::IDENTITY)).id();
        commands.entity(root).add_child(child);
        parts.push(p);
    }
    info!("Begleiter neben dem Char: {family} (Modell {fdid}, {} Teile)", parts.len());
    let seq = anim::find_seq(&model, 0).unwrap_or(0);
    Some(Pet { model, parts, seq, time: 0.0 })
}

/// CPU-Skinning: Knochenmatrizen auf die Vertices der Teile anwenden
fn skin_parts(model: &m2::Model, mats: &[Mat4], parts: &[Part], meshes: &mut Assets<Mesh>) {
    for p in parts {
        let Some(mut mesh) = meshes.get_mut(&p.mesh) else { continue };
        let (mut pos, mut nrm) = (Vec::with_capacity(p.verts.len()), Vec::with_capacity(p.verts.len()));
        for &vi in &p.verts {
            let v = &model.vertices[vi as usize];
            let (mut sp, mut sn) = (Vec3::ZERO, Vec3::ZERO);
            let (p0, n0) = (Vec3::from(v.pos), Vec3::from(v.normal));
            let mut wsum = 0.0;
            for k in 0..4 {
                let w = v.weights[k] as f32 / 255.0;
                if w == 0.0 { continue; }
                let m = mats.get(v.bones[k] as usize).copied().unwrap_or(Mat4::IDENTITY);
                sp += m.transform_point3(p0) * w; sn += m.transform_vector3(n0) * w; wsum += w;
            }
            if wsum == 0.0 { sp = p0; sn = n0; }
            pos.push(<[f32; 3]>::from(w2b(sp.into())));
            nrm.push(<[f32; 3]>::from(w2b(sn.normalize_or_zero().into())));
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    }
}

fn animate_pet(time: Res<Time>, pet: Option<ResMut<Pet>>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(mut pet) = pet else { return };
    let dur = pet.model.sequences.get(pet.seq).map(|s| s.duration.max(1)).unwrap_or(1) as f32;
    pet.time = (pet.time + time.delta_secs() * 1000.0) % dur;
    let mats = anim::bone_matrices(&pet.model, pet.seq, pet.time as u32, &pet.model.global_loops);
    skin_parts(&pet.model, &mats, &pet.parts, &mut meshes);
}

fn setup_scene(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut egui_settings: ResMut<EguiGlobalSettings>) {
    egui_settings.auto_create_primary_context = false;
    // Hauptansicht: warmes Führungslicht mit Schatten, zwei farbige Akzentlichter von hinten
    commands.spawn((DirectionalLight { illuminance: 6500.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.94, 0.86), ..default() },
        Transform::from_xyz(1.5, 3.5, 4.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y)));
    commands.spawn((PointLight { intensity: 60000.0, color: Color::srgb(0.45, 1.0, 0.35), range: 8.0, ..default() }, Transform::from_xyz(-1.6, 2.4, -1.8)));
    commands.spawn((PointLight { intensity: 45000.0, color: Color::srgb(0.7, 0.45, 1.0), range: 8.0, ..default() }, Transform::from_xyz(1.6, 1.4, -1.6)));
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.72, 0.76, 0.85), brightness: 300.0, ..default() });
    scene::setup(&mut commands, &mut meshes, &mut mats, &mut images, PORTRAIT_AT, PORTRAIT_LAYER);
    let fog = DistanceFog { color: scene::fog_color([0.35, 0.95, 0.3]), falloff: FogFalloff::Linear { start: 7.0, end: 22.0 }, ..default() };
    commands.spawn((Camera3d::default(), Camera { order: 0, ..default() }, Tonemapping::TonyMcMapface, Bloom::NATURAL, MainCam, RenderLayers::from_layers(&[0, 1]), fog,
        Transform::from_xyz(0.0, 1.3, 4.0).looking_at(Vec3::new(0.0, 1.1, 0.0), Vec3::Y)));
    // Porträt fürs Funkfenster: eigene Kamera nur auf das Double (Ebene 2), eigenes Licht dort
    commands.spawn((Camera3d::default(), Camera { order: 20, is_active: false, clear_color: ClearColorConfig::Custom(Color::srgb(0.03, 0.035, 0.04)), ..default() },
        Tonemapping::TonyMcMapface, Bloom::NATURAL, HeadCam, PORTRAIT_LAYER, Transform::from_translation(PORTRAIT_AT + Vec3::new(0.0, 2.0, 1.0)),
        // schmales Objektiv aus etwas Abstand: Porträt ohne Fischaugen-Verzerrung
        Projection::Perspective(PerspectiveProjection { fov: 0.36, ..default() })));
    for (pos, color, intensity) in [
        (Vec3::new(0.9, 2.5, 1.8), Color::srgb(1.0, 0.88, 0.7), 26000.0),   // Führungslicht, warm, schräg vorn
        (Vec3::new(-1.1, 2.0, 1.3), Color::srgb(0.6, 0.7, 1.0), 7000.0),    // Aufheller, kühl
        (Vec3::new(0.3, 2.6, -0.9), Color::srgb(0.5, 1.0, 0.45), 16000.0),  // Kante von hinten
    ] {
        commands.spawn((PointLight { intensity, color, range: 5.0, shadow_maps_enabled: false, ..default() }, Transform::from_translation(PORTRAIT_AT + pos), PORTRAIT_LAYER));
    }
    // eigene Kamera nur für die Oberfläche (zeichnet keine 3D-Szene, nur egui darüber)
    // Hdr: teilt sich die Bildtextur mit der 3D-Kamera (die sie jeden Frame leert) – sonst bleiben alte UI-Pixel stehen
    commands.spawn((Camera2d, Camera { order: 10, clear_color: ClearColorConfig::None, ..default() }, bevy::camera::Hdr, PrimaryEguiContext));
}

/// alle 2 s: hat das Spiel neue Addon-Daten geschrieben? Dann neu einlesen und ggf. umziehen.
fn live_reload(time: Res<Time>, be: Option<NonSendMut<Backend>>, mut st: ResMut<ui::UiState>, mut fx: ResMut<effects::Fx>) {
    let Some(mut be) = be else { return };
    let t = time.elapsed_secs();
    let shards = be.snap.soul_shards().clamp(0, 16) as usize;
    if fx.shards != shards { fx.shards = shards; }
    if t - be.last_check < 2.0 { return; }
    be.last_check = t;
    if !be.snap.changed_on_disk() { return; }
    let file = be.snap.file.clone();
    let Some(new) = SnapData::load(&file) else { return }; // evtl. gerade im Schreiben – beim nächsten Mal
    let regear = format!("{:?}", new.equip()) != format!("{:?}", be.snap.equip()) || new.db.get("activePet").s() != be.snap.db.get("activePet").s();
    info!("Addon-Daten neu geladen{}", if regear { ", Ausrüstung geändert" } else { "" });
    record_history(&new);
    be.snap = new;
    if regear { be.dirty = true; be.tryon = None; }
    st.funk_lines = funk_lines(&be.snap);
    st.funk_idx = 0; st.funk_pos = 1e9;
    st.history = load_history();
    st.reloaded_at = Some(std::time::Instant::now());
}

#[allow(clippy::too_many_arguments)]
fn rebuild(mut commands: Commands, be: Option<NonSendMut<Backend>>, old: Query<Entity, With<CharPart>>, mut meshes: ResMut<Assets<Mesh>>,
           mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, prev: Option<Res<Char>>,
           mut fx: ResMut<effects::Fx>, mut backdrop: ResMut<scene::Backdrop>, mut fog: Query<&mut DistanceFog>,
           mut look: (ResMut<Orbit>, Option<Res<Glue>>, Query<Entity, With<GluePart>>, Query<&mut Visibility, With<scene::ProcScene>>,
                      ResMut<GlobalAmbientLight>, Query<&mut DirectionalLight>, Query<&mut Projection, With<MainCam>>)) {
    let Some(mut be) = be else { return };
    if !be.dirty { return; }
    be.dirty = false;
    // Kulisse aus der Charakterauswahl: nur neu laden, wenn sich das Volk (die Szene) geändert hat
    let (orbit, glue, old_glue, proc_scene, ambient, sun, proj) = &mut look;
    let want = glue_fdid(&be);
    let mut glue_ok = glue.as_ref().is_some_and(|g| Some(g.fdid) == want);

    // Platz für den Begleiter: aus der Szene (Punkt 1) bzw. Bodenhöhe an der üblichen Stelle
    let mut pet_at: Option<Vec3> = if glue_ok { glue.as_ref().and_then(|g| ground_height(&meshes, g, -1.3, -0.6).map(|y| Vec3::new(-1.3, y, -0.6))) } else { None };
    if !glue_ok {
        for e in old_glue.iter() { commands.entity(e).despawn(); }
        commands.remove_resource::<Glue>();
        match spawn_glue(&mut commands, &mut meshes, &mut mats, &mut images, &be) {
            Some((g, view)) => {
                pet_at = view.pet.or_else(|| ground_height(&meshes, &g, -1.3, -0.6).map(|y| Vec3::new(-1.3, y, -0.6)));
                // Kamera genau wie in der Szene; der Char lässt sich mit der Maus drehen
                orbit.scene = Some(SceneCam { pos: view.cam_pos, target: view.cam_target, hfov: view.hfov });
                orbit.zoom = 1.0;
                orbit.char_yaw = 0.0;
                for mut p in proj.iter_mut() { if let Projection::Perspective(pp) = &mut *p { pp.far = view.far.max(60.0) * 2.0; } }
                // Licht der Szene: Umgebungslicht und Sonne in deren Farben
                let amb = g.model.lights.iter().map(|l| l.ambient).fold([0.0f32; 3], |a, b| [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
                let dif = g.model.lights.iter().filter(|l| l.kind == 0).map(|l| l.diffuse).next().unwrap_or([1.0, 0.95, 0.85]);
                if amb.iter().any(|&c| c > 0.01) { ambient.color = Color::linear_rgb(amb[0], amb[1], amb[2]); ambient.brightness = 900.0; }
                for mut d in sun.iter_mut() { d.color = Color::linear_rgb(dif[0].min(1.5), dif[1].min(1.5), dif[2].min(1.5)); }
                commands.insert_resource(g);
                glue_ok = true;
            }
            None => {
                orbit.scene = None;
                orbit.char_yaw = 0.0;
                ambient.color = Color::srgb(0.72, 0.76, 0.85); ambient.brightness = 300.0;
                for mut d in sun.iter_mut() { d.color = Color::srgb(1.0, 0.94, 0.86); }
                for mut p in proj.iter_mut() { if let Projection::Perspective(pp) = &mut *p { *pp = PerspectiveProjection::default(); } }
            }
        }
    }
    for mut v in proc_scene.iter_mut() { *v = if glue_ok { Visibility::Hidden } else { Visibility::Inherited }; }
    // Klassenfarbe für Effekte, Himmel und Porträt-Hintergrund
    let tint = scene::class_tint(be.snap.ch().get("classToken").s());
    fx.set_tint(tint, &mut mats);
    scene::set_tint(&mut backdrop, tint, &mut mats, &mut images);
    for mut f in &mut fog {
        f.color = scene::fog_color(tint);
        // mit Szene aus der Charakterauswahl kein eigener Nebel (die Szene bringt ihre Tiefe selbst mit)
        f.falloff = if glue_ok { FogFalloff::Linear { start: 400.0, end: 2000.0 } } else { FogFalloff::Linear { start: 7.0, end: 22.0 } };
    }
    for e in &old { commands.entity(e).despawn(); }
    let (keep_anim, keep_loop, keep_time) = prev.map(|c| (c.anim, c.looping, c.time)).unwrap_or((0, true, 0.0));
    match spawn_char(&mut commands, &mut meshes, &mut mats, &mut images, &be) {
        Some((mut c, p)) => {
            c.play(keep_anim, keep_loop); c.time = keep_time;
            // Höhe in der Standhaltung aus den sichtbaren Teilen (Hörner, Schultern und gebückte Haltung inklusive)
            let seq = anim::find_seq(&c.model, 0).unwrap_or(0);
            let m = anim::bone_matrices(&c.model, seq, 0, &c.model.global_loops);
            let mut top = 0.0f32;
            for p in &c.parts {
                for &vi in &p.verts {
                    let v = &c.model.vertices[vi as usize];
                    let (mut z, mut ws) = (0.0f32, 0.0f32);
                    for k in 0..4 { let w = v.weights[k] as f32 / 255.0; if w > 0.0 { z += m.get(v.bones[k] as usize).copied().unwrap_or(Mat4::IDENTITY).transform_point3(Vec3::from(v.pos)).z * w; ws += w; } }
                    top = top.max(if ws > 0.0 { z / ws } else { v.pos[2] });
                }
            }
            orbit.char_h = (top * 1.05).clamp(0.5, 4.5);
            commands.insert_resource(c);
            commands.insert_resource(p);
        }
        None => { commands.remove_resource::<Char>(); commands.remove_resource::<Portrait>(); }
    }
    // Dämon daneben (Hexenmeister), sonst weg
    match spawn_pet(&mut commands, &mut meshes, &mut mats, &mut images, &be, pet_at) { Some(p) => commands.insert_resource(p), None => commands.remove_resource::<Pet>() }
}

/// Sprechanimation (60) nur auf Kopf + Kinder legen, relativ zum Elternknochen des Kopfes
fn talk_head(model: &m2::Model, head_bone: Option<usize>, talk_time: f32, mats: &mut [Mat4]) {
    let (Some(hb), Some(seq)) = (head_bone, anim::find_seq(model, 60)) else { return };
    let hp = model.bones[hb].parent;
    if hp < 0 { return; }
    let hp = hp as usize;
    let dur = model.sequences.get(seq).map(|s| s.duration.max(1)).unwrap_or(1) as f32;
    let talk = anim::bone_matrices(model, seq, (talk_time % dur) as u32, &model.global_loops);
    let rel = mats[hp] * talk[hp].inverse();
    let mut sub = vec![false; mats.len()];
    for b in 0..mats.len() {
        let p = model.bones[b].parent;
        sub[b] = b == hb || (p >= 0 && (p as usize) < b && sub[p as usize]);
        if sub[b] { mats[b] = rel * talk[b]; }
    }
}

/// Angehängte Modelle (Schultern, Helm, Waffen) an ihre Knochen setzen
fn place_attached<F: bevy::ecs::query::QueryFilter>(attached: &[(Entity, u16, Vec3)], mats: &[Mat4], tf: &mut Query<&mut Transform, F>) {
    let conv = w2b_mat();
    let inv = conv.inverse();
    for (e, bone, at) in attached {
        let m = mats.get(*bone as usize).copied().unwrap_or(Mat4::IDENTITY);
        if let Ok(mut t) = tf.get_mut(*e) { *t = Transform::from_matrix(conv * m * Mat4::from_translation(*at) * inv); }
    }
}

/// Große Figur: spielt, was im Menü gewählt ist (redet nie mit dem Funk mit)
fn animate(time: Res<Time>, ch: Option<ResMut<Char>>, mut st: ResMut<ui::UiState>, mut fx: ResMut<effects::Fx>, mut meshes: ResMut<Assets<Mesh>>,
           mut tf: Query<&mut Transform, (Without<HeadCam>, Without<MainCam>, Without<CharRoot>)>, o: Res<Orbit>) {
    let Some(mut ch) = ch else { fx.hand_valid = false; return };
    if let Some(id) = st.anim_request.take() { let lp = ANIMS.iter().find(|a| a.0 == id).map(|a| a.3).unwrap_or(false); ch.play(id, lp); }
    let dur = ch.model.sequences.get(ch.seq).map(|s| s.duration.max(1)).unwrap_or(1) as f32;
    ch.time += time.delta_secs() * 1000.0;
    if ch.time >= dur { if ch.looping { ch.time %= dur; } else { ch.play(0, true); } }
    let mats = anim::bone_matrices(&ch.model, ch.seq, ch.time as u32, &ch.model.global_loops);
    skin_parts(&ch.model, &mats, &ch.parts, &mut meshes);
    place_attached(&ch.attached, &mats, &mut tf);
    if let Some((bone, at)) = ch.hand {
        let m = mats.get(bone as usize).copied().unwrap_or(Mat4::IDENTITY);
        fx.hand_pos = Quat::from_rotation_y(o.char_yaw) * (w2b(m.transform_point3(at).into()) * if o.scene.is_some() { o.char_scale } else { 1.0 }); fx.hand_valid = true;
        fx.casting = matches!(ch.anim, 51..=55 | 124 | 125 | 31 | 32);
    }
}

/// Porträt-Double: steht ruhig, nur der Kopf spricht, solange der Funk Text ausgibt. Kamera folgt dem Gesicht.
fn animate_portrait(time: Res<Time>, p: Option<ResMut<Portrait>>, st: Res<ui::UiState>, mut meshes: ResMut<Assets<Mesh>>,
                    mut tf: Query<&mut Transform, (Without<HeadCam>, Without<MainCam>)>, mut head_cam: Query<&mut Transform, With<HeadCam>>) {
    let Some(mut p) = p else { return };
    if st.funk_rect.is_none() { return; } // Funk zu: nichts rechnen
    let talking = st.talking || std::env::var("GROLLO_TALK").is_ok(); // GROLLO_TALK: Test, Kopf redet dauernd
    let dt = time.delta_secs() * 1000.0;
    if talking { p.talk_time += dt; } else { p.talk_time = 0.0; }
    let dur = p.model.sequences.get(p.idle).map(|s| s.duration.max(1)).unwrap_or(1) as f32;
    p.time = (p.time + dt) % dur;
    let mut mats = anim::bone_matrices(&p.model, p.idle, p.time as u32, &p.model.global_loops);
    if talking { talk_head(&p.model, p.head_bone, p.talk_time, &mut mats); }
    skin_parts(&p.model, &mats, &p.parts, &mut meshes);
    place_attached(&p.attached, &mats, &mut tf);
    if let (Some(hb), Ok(mut cam)) = (p.head_bone, head_cam.single_mut()) {
        let m = mats.get(hb).copied().unwrap_or(Mat4::IDENTITY);
        // Kopfknochen sitzt am Hals -> Gesichtsmitte etwas höher und vorn; Kamera leicht seitlich von oben, weich nachgeführt
        let face = PORTRAIT_AT + w2b(m.transform_point3(Vec3::from(p.model.bones[hb].pivot)).into()) + Vec3::new(0.0, -0.03, 0.06);
        let want = Transform::from_translation(face + Vec3::new(0.34, 0.1, 1.45)).looking_at(face, Vec3::Y);
        let k = 1.0 - (-time.delta_secs() * 6.0).exp();
        if cam.translation.distance(want.translation) > 0.5 { *cam = want; }
        else { cam.translation = cam.translation.lerp(want.translation, k); cam.rotation = cam.rotation.slerp(want.rotation, k); }
    }
}

/// Viewports: 3D links neben dem Tab-Panel, Porträtkamera im Rechteck des Funkfensters
fn layout_cameras(st: Res<ui::UiState>, windows: Query<&Window>, mut main: Query<&mut Camera, (With<MainCam>, Without<HeadCam>)>, mut head: Query<&mut Camera, (With<HeadCam>, Without<MainCam>)>) {
    let Ok(w) = windows.single() else { return };
    let sf = w.scale_factor();
    let (pw, ph) = (w.physical_width(), w.physical_height());
    // Minimiert oder mitten im Vollbild-Wechsel: 3D-Kameras aus. Ein 1 px hoher Viewport lässt die Bloom-Textur
    // auf >32768 px Breite wachsen -> wgpu-Fehler -> Absturz.
    let tiny = pw < 64 || ph < 64;
    if let Ok(mut c) = main.single_mut() {
        if tiny { c.is_active = false; c.viewport = None; }
        else {
            let left = ((w.width() - st.panel_w).max(200.0) * sf) as u32;
            c.viewport = Some(Viewport { physical_position: UVec2::ZERO, physical_size: UVec2::new(left.clamp(1, pw), ph), ..default() });
            c.is_active = true;
        }
    }
    if let Ok(mut c) = head.single_mut() {
        let mut ok = false;
        if let Some(r) = st.funk_rect.filter(|r| !tiny && r.width() > 16.0 && r.height() > 16.0) {
            let pos = UVec2::new((r.min.x.max(0.0) * sf) as u32, (r.min.y.max(0.0) * sf) as u32);
            let size = UVec2::new((r.width() * sf) as u32, (r.height() * sf) as u32);
            if pos.x + size.x <= pw && pos.y + size.y <= ph {
                c.viewport = Some(Viewport { physical_position: pos, physical_size: size, ..default() });
                ok = true;
            }
        }
        // passt nicht (Fenster gerade verkleinert): abschalten statt den alten, zu großen Viewport zu behalten
        if !ok { c.viewport = None; }
        c.is_active = ok;
    }
}

/// Maus in der 3D-Ansicht: mit Szene dreht Ziehen den Char und das Rad zoomt hinein, sonst kreist die Kamera
fn orbit(mut o: ResMut<Orbit>, buttons: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, scroll: Res<AccumulatedMouseScroll>,
         windows: Query<&Window>, st: Res<ui::UiState>, mut drag_ok: Local<bool>) {
    // Maus über der Seitenleiste (oder außerhalb): Rad und Ziehen gehören dem Text, nicht der Kamera.
    // Die Seitenleiste liegt auf egui's Hintergrundebene, deshalb reicht egui_wants_any_pointer_input allein nicht.
    let in_view = windows.single().ok().and_then(|w| w.cursor_position().map(|c| c.x < w.width() - st.panel_w)).unwrap_or(false);
    // Ziehen zählt nur, wenn es in der 3D-Ansicht angefangen hat
    if buttons.just_pressed(MouseButton::Left) || buttons.just_pressed(MouseButton::Right) { *drag_ok = in_view; }
    if o.scene.is_some() {
        if *drag_ok && buttons.pressed(MouseButton::Left) && motion.delta.x != 0.0 { o.char_yaw += motion.delta.x * 0.01; }
        if in_view && scroll.delta.y != 0.0 { o.zoom = (o.zoom * (1.0 - scroll.delta.y * 0.08)).clamp(0.45, 1.0); }
        return;
    }
    if *drag_ok && buttons.pressed(MouseButton::Left) && motion.delta != Vec2::ZERO { o.yaw -= motion.delta.x * 0.006; o.pitch = (o.pitch + motion.delta.y * 0.004).clamp(-0.4, 1.2); }
    else if *drag_ok && buttons.pressed(MouseButton::Right) && motion.delta.y != 0.0 { o.target.y = (o.target.y + motion.delta.y * 0.004).clamp(0.2, 2.4); }
    if in_view && scroll.delta.y != 0.0 { o.dist = (o.dist * (1.0 - scroll.delta.y * 0.08)).clamp(0.8, 9.0); }
}

/// Kamera setzen (läuft immer, auch wenn die Maus über der Seitenleiste ist, z. B. nach Größenänderung)
fn place_camera(mut o: ResMut<Orbit>, mut cam: Query<(&mut Transform, &mut Projection, &Camera), With<MainCam>>, mut st: ResMut<ui::UiState>) {
    if st.scene_cam != o.scene.is_some() { st.scene_cam = o.scene.is_some(); }
    let Ok((mut t, mut proj, camera)) = cam.single_mut() else { return };
    // Szene aus der Charakterauswahl: Blickrichtung und Öffnungswinkel der Szene bleiben (sonst sieht man hinter die Kulissen)
    if let Some(sc) = o.scene {
        // nie mehr zeigen als im Spiel: waagerecht höchstens der Winkel der Szene, senkrecht höchstens wie bei 4:3
        let aspect = camera.logical_viewport_size().map(|v| v.x / v.y.max(1.0)).unwrap_or(4.0 / 3.0).max(0.2);
        let half = (sc.hfov / 2.0).tan();
        let vfov = (2.0 * (half / aspect).atan()).min(2.0 * (half * 0.75).atan());
        if let Projection::Perspective(pp) = &mut *proj { if (pp.fov - vfov).abs() > 1e-4 { pp.fov = vfov; } }
        let (base, dir, scale) = frame_scene(&sc, vfov, o.char_h);
        if (o.char_scale - scale).abs() > 1e-4 { o.char_scale = scale; }
        // Zoom: auf der Blicklinie weiter nach vorn, höchstens bis gut einen Meter vor den Char
        let depth = (Vec3::new(0.0, o.char_h * scale * 0.5, 0.0) - base).dot(dir);
        let pos = base + dir * ((depth - (o.char_h * scale).max(1.0)).max(0.0) * (1.0 - o.zoom));
        let want = Transform::from_translation(pos).looking_to(dir, Vec3::Y);
        if *t != want { *t = want; }
        return;
    }
    let pos = o.target + Vec3::new(o.yaw.sin() * o.pitch.cos(), o.pitch.sin(), o.yaw.cos() * o.pitch.cos()) * o.dist;
    let want = Transform::from_translation(pos).looking_at(o.target, Vec3::Y);
    if *t != want { *t = want; }
}

/// Bildausschnitt in der Szene: die Kamera bleibt auf der Blicklinie der Szene und rückt nur so weit vor, dass der Char
/// gut zu sehen ist (der Ausschnitt liegt damit immer innerhalb dessen, was die Szene zeigt). Ist der Char für die Szene
/// zu groß (die neuen Modelle sind größer als die alten, für die die Szenen gebaut sind), wird er verkleinert.
/// Rückgabe: Kameraposition, Blickrichtung, Maßstab des Chars
fn frame_scene(sc: &SceneCam, vfov: f32, h: f32) -> (Vec3, Vec3, f32) {
    let dir = (sc.target - sc.pos).normalize_or(Vec3::NEG_Z);
    let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(dir);
    let tan = (vfov / 2.0).tan().max(0.05);
    let ndc = |cam: Vec3, p: Vec3| { let v = p - cam; v.dot(up) / (v.dot(dir).max(0.05) * tan) };
    // Platz lassen für die Animationsleiste oben und den Funk unten links
    let (top, bottom, fill) = (0.72, -0.55, 0.62);
    let head_ok = |cam: Vec3, s: f32| ndc(cam, Vec3::new(0.0, h * s, 0.0)) <= top;
    // 1. passt der Kopf von der Szenenkamera aus nicht ins Bild: Char verkleinern
    let mut scale = 1.0f32;
    if !head_ok(sc.pos, 1.0) {
        let (mut lo, mut hi) = (0.3f32, 1.0f32);
        for _ in 0..24 { let m = (lo + hi) / 2.0; if head_ok(sc.pos, m) { lo = m } else { hi = m } }
        scale = lo;
    }
    // 2. ist der Char klein im Bild: auf der Blicklinie vorrücken, bis er gut drei Viertel der Höhe füllt
    let hs = h * scale;
    let ok = |cam: Vec3| { let (yh, yf) = (ndc(cam, Vec3::new(0.0, hs, 0.0)), ndc(cam, Vec3::ZERO)); yh <= top && yf >= bottom && (yh - yf) / 2.0 <= fill };
    let depth0 = (Vec3::new(0.0, hs * 0.5, 0.0) - sc.pos).dot(dir);
    let tmax = (depth0 - hs.max(1.0) * 1.4).max(0.0);
    let mut t = 0.0f32;
    if ok(sc.pos) {
        let (mut lo, mut hi) = (0.0f32, tmax);
        for _ in 0..24 { let m = (lo + hi) / 2.0; if ok(sc.pos + dir * m) { lo = m } else { hi = m } }
        t = lo;
    }
    (sc.pos + dir * t, dir, scale)
}

/// Char drehen (nur mit Szene der Charakterauswahl; sonst dreht sich die Kamera)
fn rotate_char(o: Res<Orbit>, mut q: Query<&mut Transform, With<CharRoot>>) {
    let (r, s) = (Quat::from_rotation_y(o.char_yaw), Vec3::splat(if o.scene.is_some() { o.char_scale } else { 1.0 }));
    for mut t in &mut q { if t.rotation != r || t.scale != s { t.rotation = r; t.scale = s; } }
}

/// Testhilfe: GROLLO_DEBUGCAM=1 schreibt Kameraposition und Öffnungswinkel ins Log
fn debug_cam(mut n: Local<u32>, cam: Query<(&Transform, &Projection, &Camera), With<MainCam>>, o: Res<Orbit>) {
    if std::env::var("GROLLO_DEBUGCAM").is_err() { return; }
    *n += 1;
    if *n % 60 != 0 { return; }
    for (t, p, c) in &cam {
        let fov = if let Projection::Perspective(pp) = p { pp.fov } else { -1.0 };
        info!("Kamera-Test: Pos {:?} Zoom {:.2} Drehung {:.2} Char {:.2} m x {:.2} fov {fov:.2} viewport {:?}", t.translation, o.zoom, o.char_yaw, o.char_h, o.char_scale, c.viewport.as_ref().map(|v| v.physical_size));
    }
}

/// Testhilfe: GROLLO_SHOT=pfad.png macht nach ~5 s einen Screenshot und beendet; GROLLO_TAB=talente usw. wählt einen Tab,
/// GROLLO_ANIM=<id> spielt eine Animation
fn screenshot(mut commands: Commands, mut s: ResMut<Shot>, mut st: ResMut<ui::UiState>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = s.path.clone() else { return };
    if st.loading.as_deref().is_some_and(|l| !l.starts_with("Fehler")) { return; } // erst zählen, wenn die Spieldaten geladen sind
    s.frames += 1;
    if s.frames == 5 {
        if let Some(t) = s.tab.clone() { st.tab = ui::Tab::from_key(&t); }
    }
    if s.frames == 200 { if let Some(a) = std::env::var("GROLLO_ANIM").ok().and_then(|v| v.parse().ok()) { st.anim_request = Some(a); } }
    let at: u32 = std::env::var("GROLLO_SHOT_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    if s.frames == at { commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path)); }
    if s.frames == at + 40 { exit.write(AppExit::Success); }
}
