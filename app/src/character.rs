//! Charakter zusammenbauen wie der Spielclient: Modell nach Volk/Geschlecht, Anpassungen (Hautfarbe,
//! Gesicht, Frisur, Bart ...), Ausrüstung (Texturen auf die Haut, Geosets, angehängte Modelle).
use crate::blp::{self, Rgba};
use crate::casc::Casc;
use crate::db2::{self, Table};
use crate::m2::{Model, Skin};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub struct Db {
    pub chr_race_x_model: Table,
    pub chr_model: Table,
    pub creature_display: Table,
    pub creature_model: Table,
    pub opt: Table,
    pub choice: Table,
    pub element: Table,
    pub material: Table,
    pub geoset: Table,
    pub tex_file: Table,
    pub tex_layer: Table,
    pub model_material: Table,
    pub sections: Table,
    pub item_mod_app: Table,
    pub item_app: Table,
    pub item_display: Table,
    pub item_display_matres: Table,
    pub model_file: Table,
    pub comp_model: Table,
    pub comp_tex: Table,
    pub helmet_geo: Table,
    // Schnellzugriffe
    tex_by_matres: HashMap<u32, Vec<u32>>,
    app_by_item: HashMap<u32, u32>,
    model_by_res: HashMap<u32, Vec<u32>>,
}

const TABLES: &[(&str, u32)] = &[
    ("ChrRaceXChrModel", 3490304), ("ChrModel", 3384313), ("CreatureDisplayInfo", 1108759), ("CreatureModelData", 1365368),
    ("ChrCustomizationOption", 3384247), ("ChrCustomizationChoice", 3450554), ("ChrCustomizationElement", 3512765),
    ("ChrCustomizationMaterial", 3459652), ("ChrCustomizationGeoset", 3456171), ("TextureFileData", 982459),
    ("ChrModelTextureLayer", 3548976), ("ChrModelMaterial", 3566562), ("CharComponentTextureSections", 1360263),
    ("ItemModifiedAppearance", 982457), ("ItemAppearance", 982462), ("ItemDisplayInfo", 1266429),
    ("ItemDisplayInfoMaterialRes", 1280614), ("ModelFileData", 1337833), ("ComponentModelFileData", 1349053),
    ("ComponentTextureFileData", 1278239), ("HelmetGeosetData", 2821752),
];

impl Db {
    pub fn load(c: &Casc, dbd_dir: &Path) -> Result<Db> {
        let mut t: HashMap<&str, Table> = HashMap::new();
        for (name, fdid) in TABLES {
            let d = c.read(*fdid).with_context(|| format!("{name} lesen"))?;
            let dbd = std::fs::read_to_string(dbd_dir.join(format!("{name}.dbd"))).with_context(|| format!("{name}.dbd fehlt"))?;
            t.insert(name, db2::parse(name, &d, &dbd)?);
        }
        let mut take = |n: &str| t.remove(n).unwrap();
        let mut db = Db {
            chr_race_x_model: take("ChrRaceXChrModel"), chr_model: take("ChrModel"), creature_display: take("CreatureDisplayInfo"), creature_model: take("CreatureModelData"),
            opt: take("ChrCustomizationOption"), choice: take("ChrCustomizationChoice"), element: take("ChrCustomizationElement"),
            material: take("ChrCustomizationMaterial"), geoset: take("ChrCustomizationGeoset"), tex_file: take("TextureFileData"),
            tex_layer: take("ChrModelTextureLayer"), model_material: take("ChrModelMaterial"), sections: take("CharComponentTextureSections"),
            item_mod_app: take("ItemModifiedAppearance"), item_app: take("ItemAppearance"), item_display: take("ItemDisplayInfo"),
            item_display_matres: take("ItemDisplayInfoMaterialRes"), model_file: take("ModelFileData"), comp_model: take("ComponentModelFileData"),
            comp_tex: take("ComponentTextureFileData"), helmet_geo: take("HelmetGeosetData"),
            tex_by_matres: HashMap::new(), app_by_item: HashMap::new(), model_by_res: HashMap::new(),
        };
        for r in db.tex_file.iter() { db.tex_by_matres.entry(r.u("MaterialResourcesID")).or_default().push(r.u("FileDataID")); }
        let mut best: HashMap<u32, (i64, u32)> = HashMap::new();
        for r in db.item_mod_app.iter() {
            let e = best.entry(r.u("ItemID")).or_insert((i64::MAX, 0));
            if r.i("OrderIndex") < e.0 { *e = (r.i("OrderIndex"), r.u("ItemAppearanceID")); }
        }
        db.app_by_item = best.into_iter().map(|(k, v)| (k, v.1)).collect();
        for r in db.model_file.iter() { db.model_by_res.entry(r.u("ModelResourcesID")).or_default().push(r.u("FileDataID")); }
        Ok(db)
    }

    /// Kreaturen-Modell (z. B. Dämon): Texturen (Typ 11/12/13) und Skalierung aus der ersten passenden CreatureDisplayInfo
    pub fn creature_textures(&self, model_fdid: u32) -> Option<(Vec<u32>, f32)> {
        let models: Vec<u32> = self.creature_model.iter().filter(|r| r.u("FileDataID") == model_fdid).map(|r| r.id()).collect();
        let d = self.creature_display.iter().find(|r| models.contains(&r.u("ModelID")) && r.arr("TextureVariationFileDataID").first().copied().unwrap_or(0) != 0)?;
        let scale = d.f("CreatureModelScale");
        Some((d.arr("TextureVariationFileDataID").iter().map(|&x| x as u32).collect(), if scale > 0.0 { scale } else { 1.0 }))
    }
    /// Kreatur über ihre Anzeige-ID (Reittiere, Haustiere): (Modell-Datei, Texturvarianten, Größe)
    pub fn creature_by_display(&self, display: u32) -> Option<(u32, Vec<u32>, f32)> {
        let d = self.creature_display.row(display)?;
        let fdid = self.creature_model.row(d.u("ModelID"))?.u("FileDataID");
        if fdid == 0 { return None; }
        let scale = d.f("CreatureModelScale");
        Some((fdid, d.arr("TextureVariationFileDataID").iter().map(|&x| x as u32).collect(), if scale > 0.0 { scale } else { 1.0 }))
    }
    pub fn chr_model_for(&self, race: u32, sex: u32) -> Option<u32> {
        self.chr_race_x_model.iter().map(|r| r.u("ChrModelID")).find(|&m| self.chr_race_x_model.iter().any(|r| r.i("ChrRacesID") == race as i64 && r.u("ChrModelID") == m) && self.chr_model.row(m).map(|x| x.i("Sex") == sex as i64).unwrap_or(false))
    }

    pub fn display_for_item(&self, item: u32) -> Option<u32> {
        let app = *self.app_by_item.get(&item)?;
        Some(self.item_app.row(app)?.u("ItemDisplayInfoID")).filter(|&d| d != 0)
    }

    /// Textur-Dateien zu einer Material-Ressource, passend zu Volk/Geschlecht (ComponentTextureFileData)
    pub fn textures_for(&self, matres: u32, race: u32, sex: u32) -> Option<u32> {
        let list = self.tex_by_matres.get(&matres)?;
        let score = |fd: u32| match self.comp_tex.row(fd) {
            None => 1,
            Some(r) => {
                let (rr, g) = (r.i("RaceID"), r.i("GenderIndex"));
                if rr == race as i64 && (g == sex as i64 || g == 2) { 4 } else if rr == 0 && (g == sex as i64 || g == 2) { 3 } else if rr == 0 || rr == race as i64 { 2 } else { 0 }
            }
        };
        list.iter().copied().filter(|&fd| score(fd) > 0).max_by_key(|&fd| score(fd))
    }

    /// Modell-Dateien zu einer Modell-Ressource; `pos` 0 = links, 1 = rechts (Schultern), passend zu Volk/Geschlecht
    pub fn models_for(&self, res: u32, race: u32, sex: u32, pos: Option<i64>) -> Option<u32> {
        let list = self.model_by_res.get(&res)?;
        let score = |fd: u32| match self.comp_model.row(fd) {
            None => 1,
            Some(r) => {
                if let Some(p) = pos { if r.i("PositionIndex") != p && r.i("PositionIndex") != -1 { return 0; } }
                let (rr, g) = (r.i("RaceID"), r.i("GenderIndex"));
                if rr == race as i64 && (g == sex as i64 || g == 2) { 4 } else if rr == 0 && (g == sex as i64 || g == 2) { 3 } else if rr == 0 { 2 } else { 0 }
            }
        };
        list.iter().copied().filter(|&fd| score(fd) > 0).max_by_key(|&fd| score(fd))
    }
}

/// Ein Gegenstand am Charakter: Inventarplatz (WoW slotId) + Item-ID
#[derive(Clone, Debug)]
pub struct Equip { pub slot: u32, pub item: u32, pub inv_type: String }

pub struct Attached { pub model: Model, pub skin: Skin, pub texture: Option<Rgba>, pub attach_id: u32, pub slot: u32 }

pub struct Built {
    pub model: Model,
    pub skin: Skin,
    pub geosets: HashSet<u16>,
    /// M2-Texturtyp -> Bild (1 = Haut zusammengesetzt, 6 = Haare, 19 = Augen, 2 = Umhang ...)
    pub textures: HashMap<u32, Rgba>,
    /// Hart verdrahtete Texturen (Typ 0) nach Texturindex
    pub fixed: HashMap<usize, Rgba>,
    pub attached: Vec<Attached>,
    pub log: Vec<String>,
}

fn load_tex(c: &Casc, fdid: u32) -> Option<Rgba> { c.read(fdid).ok().and_then(|d| blp::decode(&d).ok()) }

fn blit(dst: &mut Rgba, src: &Rgba, x: u32, y: u32, w: u32, h: u32, mode: i64) {
    for yy in 0..h {
        for xx in 0..w {
            let (dx, dy) = (x + xx, y + yy);
            if dx >= dst.w || dy >= dst.h { continue; }
            let s = src.sample((xx as f32 + 0.5) / w as f32, (yy as f32 + 0.5) / h as f32);
            let i = ((dy * dst.w + dx) * 4) as usize;
            let d = [dst.px[i] as f32, dst.px[i + 1] as f32, dst.px[i + 2] as f32, dst.px[i + 3] as f32];
            // Mischmodi wie im Client (ChrModelTextureLayer.BlendMode): 0/1 kopieren (inkl. Alpha),
            // 4 multiplizieren, 5 mod2x, 6 overlay, 7/8 screen, sonst Alpha-Überblendung (2, 9, 15 ...)
            if mode == 0 || mode == 1 { for k in 0..4 { dst.px[i + k] = s[k].clamp(0.0, 255.0) as u8; } continue; }
            let a = s[3] / 255.0;
            let mut o = d;
            for k in 0..3 {
                let (sc, dc) = (s[k] / 255.0, d[k] / 255.0);
                let r = match mode {
                    4 => dc * sc,
                    5 => (dc * sc * 2.0).min(1.0),
                    6 => if dc < 0.5 { 2.0 * dc * sc } else { 1.0 - 2.0 * (1.0 - dc) * (1.0 - sc) },
                    7 | 8 => 1.0 - (1.0 - dc) * (1.0 - sc),
                    _ => sc,
                };
                o[k] = (dc * (1.0 - a) + r * a) * 255.0;
            }
            for k in 0..3 { dst.px[i + k] = o[k].clamp(0.0, 255.0) as u8; }
        }
    }
}

/// Geoset-Gruppen der Ausrüstung (ItemDisplayInfo.GeosetGroup) -> Geoset-Gruppe am Modell
fn item_geosets(inv: &str, groups: &[i64], set: &mut HashMap<u16, u16>) {
    let g = |i: usize| groups.get(i).copied().unwrap_or(0) as u16;
    let mut put = |grp: u16, v: u16| { set.insert(grp, grp * 100 + 1 + v); };
    match inv {
        "INVTYPE_HAND" => put(4, g(0)),
        "INVTYPE_FEET" => { put(5, g(0)); }
        "INVTYPE_CHEST" | "INVTYPE_ROBE" => { put(8, g(0)); put(10, g(1)); if g(2) > 0 { put(13, g(2)); } }
        "INVTYPE_BODY" => { put(8, g(0)); }
        "INVTYPE_LEGS" => { put(11, g(0)); put(9, g(1)); if g(2) > 0 { put(13, g(2)); } }
        "INVTYPE_WAIST" => put(18, g(0)),
        "INVTYPE_CLOAK" => put(15, g(0)),
        "INVTYPE_TABARD" => put(12, g(0)),
        _ => {}
    }
}

/// Anhängepunkte der Modelle (M2-Attachment-IDs)
fn attach_points(inv: &str) -> Vec<(u32, Option<i64>)> {
    match inv {
        "INVTYPE_HEAD" => vec![(11, None)],
        "INVTYPE_SHOULDER" => vec![(6, Some(0)), (5, Some(1))],
        "INVTYPE_WEAPONMAINHAND" | "INVTYPE_WEAPON" | "INVTYPE_2HWEAPON" | "INVTYPE_STAFF" => vec![(1, None)],
        "INVTYPE_HOLDABLE" | "INVTYPE_WEAPONOFFHAND" | "INVTYPE_SHIELD" => vec![(2, None)],
        // Zauberstäbe/Fernkampf zeigt die Armory nicht am Charakter

        _ => vec![],
    }
}

pub struct Look { pub race: u32, pub sex: u32, pub choices: HashMap<u32, u32> }
/// Schlüssel 0 in `choices` (keine echte Options-ID) merkt sich "Helm ausblenden" – so landet es mit in look.txt
pub const HIDE_HELM_KEY: u32 = 0;
impl Look { pub fn hide_helm(&self) -> bool { self.choices.get(&HIDE_HELM_KEY) == Some(&1) } }

pub fn build(c: &Casc, db: &Db, look: &Look, equip: &[Equip]) -> Result<Built> {
    let mut log = vec![];
    let chr = db.chr_model_for(look.race, look.sex).context("kein ChrModel für Volk/Geschlecht")?;
    let cm = db.chr_model.row(chr).unwrap();
    let disp = db.creature_display.row(cm.u("DisplayID")).context("CreatureDisplayInfo")?;
    let model_fdid = db.creature_model.row(disp.u("ModelID")).context("CreatureModelData")?.u("FileDataID");
    let file = c.read(model_fdid)?;
    let model = load_model_with_anims(c, &file)?;
    let skin = Skin::parse(&c.read(*model.skin_fdids.first().context("keine Skin-Datei")?)?)?;
    log.push(format!("Modell {} ({} Vertices, {} Knochen, {} Animationen)", model_fdid, model.vertices.len(), model.bones.len(), model.sequences.len()));

    // --- Anpassungen: gewählte Choices (Standard = erste je Option)
    let mut opts: Vec<_> = db.opt.iter().filter(|o| o.u("ChrModelID") == chr).collect();
    opts.sort_by_key(|o| o.i("OrderIndex"));
    let mut chosen: Vec<u32> = vec![];
    for o in &opts {
        let pick = look.choices.get(&o.id()).copied().or_else(|| {
            let mut chs: Vec<_> = db.choice.iter().filter(|x| x.u("ChrCustomizationOptionID") == o.id()).collect();
            chs.sort_by_key(|x| x.i("OrderIndex"));
            // Frisur noch nie eingestellt: lieber die erste echte Frisur als "Glatze" (die steht in den Daten vorn)
            chs.iter().find(|x| !matches!(x.s("Name_lang"), "Glatze" | "Bald")).or(chs.first()).map(|x| x.id())
        });
        if let Some(p) = pick { chosen.push(p); }
    }
    let chosen_set: HashSet<u32> = chosen.iter().copied().collect();
    let mut geo_groups: HashMap<u16, u16> = HashMap::new(); // Gruppe -> Geoset-ID
    let mut target_tex: HashMap<i64, u32> = HashMap::new(); // ChrModelTextureTarget -> Textur-FDID
    for el in db.element.iter() {
        if !chosen_set.contains(&el.u("ChrCustomizationChoiceID")) { continue; }
        let rel = el.u("RelatedChrCustomizationChoiceID");
        if rel != 0 && !chosen_set.contains(&rel) { continue; }
        if let Some(g) = db.geoset.row(el.u("ChrCustomizationGeosetID")) {
            let t = g.i("GeosetType") as u16;
            geo_groups.insert(t, t * 100 + g.i("GeosetID") as u16);
        }
        if let Some(m) = db.material.row(el.u("ChrCustomizationMaterialID")) {
            if let Some(fd) = db.textures_for(m.u("MaterialResourcesID"), look.race, look.sex) { target_tex.insert(m.i("ChrModelTextureTargetID"), fd); }
        }
    }

    // --- Ausrüstung: Geosets + Texturen pro Abschnitt + Modelle
    let mut item_secs: Vec<(i64, u32)> = vec![]; // (Abschnitt, Textur-FDID)
    let mut cloak_tex: Option<u32> = None;
    let mut attached = vec![];
    // Schichtreihenfolge wie im Client: Hemd < Hose < Stiefel < Brust/Robe < Armschienen < Handschuhe < Gürtel < Wappenrock
    let layer_of = |inv: &str| match inv { "INVTYPE_BODY" => 0, "INVTYPE_LEGS" => 1, "INVTYPE_FEET" => 2, "INVTYPE_CHEST" | "INVTYPE_ROBE" => 3,
        "INVTYPE_WRIST" => 4, "INVTYPE_HAND" => 5, "INVTYPE_WAIST" => 6, "INVTYPE_TABARD" => 7, _ => 8 };
    let mut equip: Vec<&Equip> = equip.iter().collect();
    equip.sort_by_key(|e| layer_of(&e.inv_type));
    let mut helm_hide: HashSet<u16> = HashSet::new();
    for e in equip {
        if e.inv_type == "INVTYPE_HEAD" && look.hide_helm() { continue; }
        let Some(did) = db.display_for_item(e.item) else { log.push(format!("Item {}: kein Aussehen gefunden", e.item)); continue };
        let Some(d) = db.item_display.row(did) else { log.push(format!("Item {}: Anzeige {did} fehlt", e.item)); continue };
        if e.inv_type == "INVTYPE_HEAD" {
            // HelmetGeosetVis[0] = männlich, [1] = weiblich -> Gruppen, die der Helm bei diesem Volk verdeckt (Haare, Ohren …)
            let vis = d.arr("HelmetGeosetVis").get(look.sex as usize).copied().unwrap_or(0);
            if vis != 0 {
                for r in db.helmet_geo.iter().filter(|r| r.i("HelmetGeosetVisDataID") == vis && (r.u("RaceID") == look.race || r.i("RaceBitSelection") == 3)) {
                    helm_hide.insert(r.i("HideGeosetGroup") as u16);
                }
            }
        }
        item_geosets(&e.inv_type, &d.arr("GeosetGroup"), &mut geo_groups);
        for r in db.item_display_matres.iter().filter(|r| r.u("ItemDisplayInfoID") == did) {
            if let Some(fd) = db.textures_for(r.u("MaterialResourcesID"), look.race, look.sex) { item_secs.push((r.i("ComponentSection"), fd)); }
        }
        let res = d.arr("ModelResourcesID");
        let mats = d.arr("ModelMaterialResourcesID");
        if e.inv_type == "INVTYPE_CLOAK" {
            if let Some(fd) = mats.first().and_then(|&m| db.textures_for(m as u32, look.race, look.sex)) { cloak_tex = Some(fd); }
        }
        for (k, (aid, pos)) in attach_points(&e.inv_type).into_iter().enumerate() {
            let ri = if pos == Some(1) { 1 } else { 0 };
            let r = res.get(ri).copied().unwrap_or(0) as u32;
            let r = if r == 0 { res.first().copied().unwrap_or(0) as u32 } else { r };
            if r == 0 { continue; }
            let Some(mfd) = db.models_for(r, look.race, look.sex, pos) else { log.push(format!("Item {}: Modell zu Ressource {r} fehlt", e.item)); continue };
            let mat = mats.get(ri).copied().filter(|&m| m != 0).or(mats.first().copied()).unwrap_or(0) as u32;
            let texture = db.textures_for(mat, look.race, look.sex).and_then(|fd| load_tex(c, fd));
            match c.read(mfd).and_then(|f| { let m = Model::parse(&f, &|_, _| None)?; let s = Skin::parse(&c.read(*m.skin_fdids.first().context("skin")?)?)?; Ok((m, s)) }) {
                Ok((m, s)) => { log.push(format!("Item {} ({}): Modell {} an Punkt {}", e.item, e.inv_type, mfd, aid)); attached.push(Attached { model: m, skin: s, texture, attach_id: aid, slot: e.slot }); }
                Err(err) => log.push(format!("Item {}: Modell {mfd} nicht lesbar: {err}", e.item)),
            }
            let _ = k;
        }
    }

    // --- Geosets: Körper (0) + Frisur + gewählte/Standardvarianten je Gruppe
    let mut geosets: HashSet<u16> = HashSet::new();
    geosets.insert(0);
    let present: HashSet<u16> = skin.submeshes.iter().map(|s| s.id).collect();
    // Gruppen ohne Anpassungsoption: Standardvariante (bei HD-Modellen nicht immer x01).
    // 16 Nasenring, 17 Augenleuchten, 35 Ohrringe, 51 Augen-Variante: aus; 32 Kopf: Variante 2
    let fixed_default: HashMap<u16, u16> = [(16, 0), (17, 0), (35, 0), (51, 0), (32, 2), (33, 1), (40, 1)].into_iter().collect();
    for grp in 0..60u16 {
        if let Some(&id) = geo_groups.get(&grp) { if id % 100 != 0 || grp == 0 { geosets.insert(id); } continue; }
        if grp == 0 { continue; }
        let def = grp * 100 + fixed_default.get(&grp).copied().unwrap_or(1);
        if def % 100 != 0 && present.contains(&def) { geosets.insert(def); }
    }
    // Helm verdeckt Gruppen: alles aus der Gruppe raus (bei Gruppe 0 = Frisur bleibt der Grundkörper 0)
    if !helm_hide.is_empty() {
        geosets.retain(|&id| id == 0 || !helm_hide.contains(&(id / 100)));
        log.push(format!("Helm blendet Gruppen aus: {:?}", { let mut v: Vec<_> = helm_hide.iter().copied().collect(); v.sort(); v }));
    }

    // --- Texturen zusammensetzen
    let layout = cm.u("CharComponentTextureLayoutID");
    let secs: HashMap<i64, (u32, u32, u32, u32)> = db.sections.iter().filter(|s| s.u("CharComponentTextureLayoutID") == layout)
        .map(|s| (s.i("SectionType"), (s.u("X"), s.u("Y"), s.u("Width"), s.u("Height")))).collect();
    let mut textures = HashMap::new();
    let mut cache: HashMap<u32, Option<Rgba>> = HashMap::new();
    let mut get = |fd: u32| cache.entry(fd).or_insert_with(|| load_tex(c, fd)).clone();
    for mm in db.model_material.iter().filter(|m| m.u("CharComponentTextureLayoutsID") == layout) {
        let ttype = mm.u("TextureType");
        let mut canvas = Rgba::new(mm.u("Width"), mm.u("Height"));
        let mut layers: Vec<_> = db.tex_layer.iter().filter(|l| l.u("CharComponentTextureLayoutsID") == layout && l.u("TextureType") == ttype).collect();
        layers.sort_by_key(|l| l.i("Layer"));
        for l in layers {
            for tgt in l.arr("ChrModelTextureTargetID") {
                if tgt == 0 { continue; }
                let Some(&fd) = target_tex.get(&tgt) else { continue };
                let Some(img) = get(fd) else { continue };
                let mask = l.i("TextureSectionTypeBitMask");
                if mask == -1 { let (cw, ch) = (canvas.w, canvas.h); blit(&mut canvas, &img, 0, 0, cw, ch, l.i("BlendMode")); }
                else { for (st, r) in &secs { if mask & (1 << st) != 0 { blit(&mut canvas, &img, r.0, r.1, r.2, r.3, l.i("BlendMode")); } } }
            }
        }
        if ttype == 1 {
            // Ausrüstung über die Haut legen
            for (sec, fd) in &item_secs {
                if let (Some(r), Some(img)) = (secs.get(sec), get(*fd)) { blit(&mut canvas, &img, r.0, r.1, r.2, r.3, 1); }
            }
        }
        textures.insert(ttype, canvas);
    }
    if let Some(img) = cloak_tex.and_then(|fd| get(fd)) { textures.insert(2, img); }
    let mut fixed = HashMap::new();
    for (i, &fd) in model.texture_fdids.iter().enumerate() {
        if fd != 0 && model.textures.get(i).map(|t| t.kind == 0).unwrap_or(false) { if let Some(t) = get(fd) { fixed.insert(i, t); } }
    }
    log.push(format!("Geosets: {:?}", { let mut v: Vec<_> = geosets.iter().copied().collect(); v.sort(); v }));
    Ok(Built { model, skin, geosets, textures, fixed, attached, log })
}

/// M2 laden und externe .anim-Dateien (AFID) für die Sequenzen mitladen
pub fn load_model_with_anims(c: &Casc, file: &[u8]) -> Result<Model> {
    let none = |_: u16, _: u16| -> Option<&[u8]> { None };
    let probe = Model::parse(file, &none)?;
    let mut anims: HashMap<(u16, u16), Vec<u8>> = HashMap::new();
    // nur die wichtigsten Animationen laden: Stand (0), Zaubern (51-55), Bereit (25-27), Reden (60), Emotes
    let wanted: HashSet<u16> = [0u16, 26, 31, 32, 51, 52, 53, 54, 55, 60, 64, 65, 66, 67, 68, 69, 70, 73, 74, 80, 82, 84, 124, 125].into_iter().collect();
    for (id, sub, fd) in &probe.anim_fdids {
        if *fd == 0 || !wanted.contains(id) { continue; }
        if let Ok(d) = c.read(*fd) {
            // Legion+: .anim kann gechunkt sein (AFM2), die Offsets beziehen sich auf den Chunk-Inhalt
            let body = if d.len() > 8 && &d[..4] == b"AFM2" { crate::m2::chunks(&d).into_iter().find(|(m, _)| m == b"AFM2").map(|x| x.1.to_vec()).unwrap_or(d) } else { d };
            anims.insert((*id, *sub), body);
        }
    }
    let lookup = |id: u16, sub: u16| -> Option<&[u8]> { anims.get(&(id, sub)).map(|v| v.as_slice()) };
    Model::parse(file, &lookup)
}
