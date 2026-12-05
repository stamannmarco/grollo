//! Eigener Leser fuer moderne M2-Modelle (MD21-Chunk mit MD20 innen, Version 264-274) und .skin-Dateien.
#![allow(dead_code)]
use anyhow::{bail, Context, Result};

#[derive(Clone, Copy, Debug)]
pub struct Arr { pub n: u32, pub ofs: u32 }

pub struct R<'a> { pub d: &'a [u8] }
impl<'a> R<'a> {
    pub fn u8(&self, o: usize) -> u8 { self.d[o] }
    pub fn u16(&self, o: usize) -> u16 { u16::from_le_bytes([self.d[o], self.d[o + 1]]) }
    pub fn i16(&self, o: usize) -> i16 { self.u16(o) as i16 }
    pub fn u32(&self, o: usize) -> u32 { u32::from_le_bytes(self.d[o..o + 4].try_into().unwrap()) }
    pub fn i32(&self, o: usize) -> i32 { self.u32(o) as i32 }
    pub fn f32(&self, o: usize) -> f32 { f32::from_le_bytes(self.d[o..o + 4].try_into().unwrap()) }
    pub fn v3(&self, o: usize) -> [f32; 3] { [self.f32(o), self.f32(o + 4), self.f32(o + 8)] }
    pub fn arr(&self, o: usize) -> Arr { Arr { n: self.u32(o), ofs: self.u32(o + 4) } }
    /// Offsets der Elemente eines Arrays mit fester Elementgroesse
    pub fn items(&self, a: Arr, size: usize) -> Result<Vec<usize>> {
        let end = a.ofs as usize + a.n as usize * size;
        if a.n > 0 && end > self.d.len() { bail!("Array ausserhalb der Datei ({} x {} @ {})", a.n, size, a.ofs); }
        Ok((0..a.n as usize).map(|i| a.ofs as usize + i * size).collect())
    }
}

pub fn chunks(d: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut v = vec![];
    let mut p = 0;
    while p + 8 <= d.len() {
        let mut m = [0u8; 4];
        m.copy_from_slice(&d[p..p + 4]);
        let s = u32::from_le_bytes(d[p + 4..p + 8].try_into().unwrap()) as usize;
        v.push((m, &d[p + 8..(p + 8 + s).min(d.len())]));
        p += 8 + s;
    }
    v
}

#[derive(Clone, Debug, Default)]
pub struct Vertex { pub pos: [f32; 3], pub weights: [u8; 4], pub bones: [u8; 4], pub normal: [f32; 3], pub uv: [f32; 2], pub uv2: [f32; 2] }
#[derive(Clone, Debug)]
pub struct Texture { pub kind: u32, pub flags: u32 }
#[derive(Clone, Debug)]
pub struct Material { pub flags: u16, pub blend: u16 }
#[derive(Clone, Debug)]
pub struct Sequence { pub id: u16, pub sub: u16, pub duration: u32, pub flags: u32, pub alias_next: u16 }
/// Animationsspur: pro Sequenz Zeitstempel + Werte
#[derive(Clone, Debug)]
pub struct Track<T> { pub interp: u16, pub global_seq: i16, pub per_seq: Vec<(Vec<u32>, Vec<T>)> }
#[derive(Clone, Debug)]
pub struct Bone { pub key_id: i32, pub flags: u32, pub parent: i16, pub pivot: [f32; 3], pub trans: Track<[f32; 3]>, pub rot: Track<[f32; 4]>, pub scale: Track<[f32; 3]> }
#[derive(Clone, Debug)]
pub struct Attachment { pub id: u32, pub bone: u16, pub pos: [f32; 3] }
/// Kamera im Modell (Glue-Szenen der Charakterauswahl): Position und Ziel in Modellkoordinaten, Öffnungswinkel in Bogenmaß
#[derive(Clone, Debug)]
pub struct Camera { pub pos: [f32; 3], pub target: [f32; 3], pub fov: f32, pub near: f32, pub far: f32 }
/// Licht im Modell: 0 gerichtet, 1 Punkt; Farben als erster Wert der Spur, mit Intensität verrechnet
#[derive(Clone, Debug)]
pub struct Light { pub kind: u16, pub bone: i16, pub pos: [f32; 3], pub ambient: [f32; 3], pub diffuse: [f32; 3] }

pub struct Model {
    pub version: u32,
    pub name: String,
    pub global_loops: Vec<u32>,
    pub sequences: Vec<Sequence>,
    pub bones: Vec<Bone>,
    pub vertices: Vec<Vertex>,
    pub textures: Vec<Texture>,
    pub materials: Vec<Material>,
    pub bone_lookup: Vec<u16>,
    pub texture_lookup: Vec<u16>,
    pub attachments: Vec<Attachment>,
    pub attachment_lookup: Vec<i16>,
    /// Farbe/Deckkraft je Farbeintrag (erster Wert der ersten Sequenz) und Textur-Gewichte; über Batch.color bzw. Batch.weight
    pub colors: Vec<[f32; 4]>,
    pub tex_weights: Vec<f32>,
    pub weight_lookup: Vec<u16>,
    pub cameras: Vec<Camera>,
    pub lights: Vec<Light>,
    pub skin_fdids: Vec<u32>,
    pub texture_fdids: Vec<u32>,
    pub anim_fdids: Vec<(u16, u16, u32)>,
    pub skel_fdid: Option<u32>,
    pub bone_fdids: Vec<u32>,
}

fn quat(r: &R, o: usize) -> [f32; 4] {
    let c = |v: i16| if v < 0 { (v as f32 + 32768.0) / 32767.0 } else { (v as f32 - 32767.0) / 32767.0 };
    [c(r.i16(o)), c(r.i16(o + 2)), c(r.i16(o + 4)), c(r.i16(o + 6))]
}

/// Externe Animationsdaten pro Sequenz-Index (Inhalt der .anim-Datei), falls vorhanden
pub type ExtFn<'a> = dyn Fn(usize) -> Option<&'a [u8]> + 'a;

fn track<T: Clone>(r: &R, o: usize, size: usize, dec: &dyn Fn(&R, usize) -> T, ext: &ExtFn) -> Track<T> {
    let ts = r.arr(o + 4);
    let vs = r.arr(o + 12);
    let mut per = Vec::with_capacity(ts.n as usize);
    for i in 0..ts.n as usize {
        let ta = r.arr(ts.ofs as usize + i * 8);
        let va = r.arr(vs.ofs as usize + i * 8);
        let src = match ext(i) { Some(d) => R { d }, None => R { d: r.d } };
        let fits = (ta.ofs as usize + ta.n as usize * 4) <= src.d.len() && (va.ofs as usize + va.n as usize * size) <= src.d.len();
        if ta.n == 0 || !fits { per.push((vec![], vec![])); continue; }
        let t = (0..ta.n as usize).map(|k| src.u32(ta.ofs as usize + k * 4)).collect();
        let v = (0..va.n as usize).map(|k| dec(&src, va.ofs as usize + k * size)).collect();
        per.push((t, v));
    }
    Track { interp: r.u16(o), global_seq: r.i16(o + 2), per_seq: per }
}

impl Model {
    /// `anims(anim_id, sub_id)` liefert den Inhalt der passenden .anim-Datei fuer Sequenzen mit externen Daten.
    pub fn parse<'a>(file: &'a [u8], anims: &'a dyn Fn(u16, u16) -> Option<&'a [u8]>) -> Result<Model> {
        let cs = chunks(file);
        let md20: &[u8] = if &file[..4] == b"MD21" {
            cs.iter().find(|(m, _)| m == b"MD21").context("MD21 fehlt")?.1
        } else if &file[..4] == b"MD20" { file } else { bail!("keine M2-Datei") };
        let r = R { d: md20 };
        if &md20[..4] != b"MD20" { bail!("MD20 fehlt im MD21-Chunk"); }
        let version = r.u32(4);
        let name = { let a = r.arr(8); String::from_utf8_lossy(&md20[a.ofs as usize..(a.ofs + a.n) as usize]).trim_end_matches('\0').to_string() };
        let sequences: Vec<Sequence> = r.items(r.arr(28), 64)?.into_iter()
            .map(|o| Sequence { id: r.u16(o), sub: r.u16(o + 2), duration: r.u32(o + 4), flags: r.u32(o + 12), alias_next: r.u16(o + 62) }).collect();
        let seqs = sequences.clone();
        let ext_for = move |i: usize| -> Option<&'a [u8]> {
            let s = seqs.get(i)?;
            if s.flags & 0x20 != 0 { return None; } // 0x20 = Daten liegen in der M2 selbst
            anims(s.id, s.sub)
        };
        let v3 = |r: &R, o: usize| r.v3(o);
        let mut bones = vec![];
        for o in r.items(r.arr(44), 88)? {
            bones.push(Bone {
                key_id: r.i32(o), flags: r.u32(o + 4), parent: r.i16(o + 8),
                trans: track(&r, o + 16, 12, &v3, &ext_for),
                rot: track(&r, o + 36, 8, &quat, &ext_for),
                scale: track(&r, o + 56, 12, &v3, &ext_for),
                pivot: r.v3(o + 76),
            });
        }
        let vertices = r.items(r.arr(60), 48)?.into_iter().map(|o| Vertex {
            pos: r.v3(o), weights: [r.u8(o + 12), r.u8(o + 13), r.u8(o + 14), r.u8(o + 15)], bones: [r.u8(o + 16), r.u8(o + 17), r.u8(o + 18), r.u8(o + 19)],
            normal: r.v3(o + 20), uv: [r.f32(o + 32), r.f32(o + 36)], uv2: [r.f32(o + 40), r.f32(o + 44)],
        }).collect();
        let textures = r.items(r.arr(80), 16)?.into_iter().map(|o| Texture { kind: r.u32(o), flags: r.u32(o + 4) }).collect();
        let materials = r.items(r.arr(112), 4)?.into_iter().map(|o| Material { flags: r.u16(o), blend: r.u16(o + 2) }).collect();
        let bone_lookup = r.items(r.arr(120), 2)?.into_iter().map(|o| r.u16(o)).collect();
        let texture_lookup = r.items(r.arr(128), 2)?.into_iter().map(|o| r.u16(o)).collect();
        let attachments = r.items(r.arr(240), 40)?.into_iter().map(|o| Attachment { id: r.u32(o), bone: r.u16(o + 4), pos: r.v3(o + 8) }).collect();
        let attachment_lookup = r.items(r.arr(248), 2)?.into_iter().map(|o| r.i16(o)).collect();
        let u32s = |c: &[u8]| c.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
        let global_loops = r.items(r.arr(20), 4)?.into_iter().map(|o| r.u32(o)).collect();
        let none = |_: usize| -> Option<&[u8]> { None };
        let fixed16 = |r: &R, o: usize| r.i16(o) as f32 / 32767.0;
        let f32v = |r: &R, o: usize| r.f32(o);
        let first = |t: &Track<f32>, def: f32| t.per_seq.iter().find_map(|(_, v)| v.first().copied()).unwrap_or(def);
        let first3 = |t: &Track<[f32; 3]>, def: [f32; 3]| t.per_seq.iter().find_map(|(_, v)| v.first().copied()).unwrap_or(def);
        let colors = r.items(r.arr(0x48), 40).unwrap_or_default().into_iter().map(|o| {
            let c = first3(&track(&r, o, 12, &v3, &none), [1.0, 1.0, 1.0]);
            let a = first(&track(&r, o + 20, 2, &fixed16, &none), 1.0);
            [c[0], c[1], c[2], a]
        }).collect();
        let tex_weights = r.items(r.arr(0x58), 20).unwrap_or_default().into_iter().map(|o| first(&track(&r, o, 2, &fixed16, &none), 1.0)).collect();
        let weight_lookup = r.items(r.arr(0x90), 2).unwrap_or_default().into_iter().map(|o| r.u16(o)).collect();
        // Kamera: Grundposition + erster Wert der Spur (Spline-Schlüssel: Wert, Tangente rein, Tangente raus)
        let spline3 = |r: &R, o: usize| r.v3(o);
        let spline1 = |r: &R, o: usize| r.f32(o);
        let cameras = r.items(r.arr(0x110), 116).unwrap_or_default().into_iter().map(|o| {
            let add = |a: [f32; 3], b: [f32; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
            let p = first3(&track(&r, o + 12, 36, &spline3, &none), [0.0; 3]);
            let t = first3(&track(&r, o + 44, 36, &spline3, &none), [0.0; 3]);
            let fov = first(&track(&r, o + 96, 12, &spline1, &none), 0.95);
            Camera { pos: add(r.v3(o + 32), p), target: add(r.v3(o + 64), t), fov, near: r.f32(o + 8), far: r.f32(o + 4) }
        }).collect();
        let lights = r.items(r.arr(0x108), 156).unwrap_or_default().into_iter().map(|o| {
            let amb = first3(&track(&r, o + 16, 12, &v3, &none), [0.0; 3]);
            let ai = first(&track(&r, o + 36, 4, &f32v, &none), 0.0);
            let dif = first3(&track(&r, o + 56, 12, &v3, &none), [0.0; 3]);
            let di = first(&track(&r, o + 76, 4, &f32v, &none), 0.0);
            Light { kind: r.u16(o), bone: r.i16(o + 2), pos: r.v3(o + 4), ambient: amb.map(|c| c * ai), diffuse: dif.map(|c| c * di) }
        }).collect();
        let mut m = Model { version, name, global_loops, sequences, bones, vertices, textures, materials, bone_lookup, texture_lookup, attachments, attachment_lookup,
            colors, tex_weights, weight_lookup, cameras, lights,
            skin_fdids: vec![], texture_fdids: vec![], anim_fdids: vec![], skel_fdid: None, bone_fdids: vec![] };
        for (mg, c) in cs {
            match &mg {
                b"SFID" => m.skin_fdids = u32s(c),
                b"TXID" => m.texture_fdids = u32s(c),
                b"BFID" => m.bone_fdids = u32s(c),
                b"SKID" => m.skel_fdid = u32s(c).first().copied(),
                b"AFID" => m.anim_fdids = c.chunks_exact(8).map(|b| (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]), u32::from_le_bytes(b[4..8].try_into().unwrap()))).collect(),
                _ => {}
            }
        }
        Ok(m)
    }
}

#[derive(Clone, Debug)]
pub struct Submesh { pub id: u16, pub vstart: u32, pub vcount: u16, pub istart: u32, pub icount: u32, pub bone_combo: u16, pub center: [f32; 3] }
#[derive(Clone, Debug)]
pub struct Batch { pub flags: u8, pub priority: i8, pub shader: u16, pub submesh: u16, pub material: u16, pub tex_count: u16, pub tex_combo: u16, pub color: i16, pub layer: u16, pub weight: u16 }
pub struct Skin { pub vertices: Vec<u16>, pub indices: Vec<u16>, pub submeshes: Vec<Submesh>, pub batches: Vec<Batch> }

impl Skin {
    pub fn parse(d: &[u8]) -> Result<Skin> {
        let r = R { d };
        if &d[..4] != b"SKIN" { bail!("keine SKIN-Datei"); }
        let vertices = r.items(r.arr(4), 2)?.into_iter().map(|o| r.u16(o)).collect();
        let indices = r.items(r.arr(12), 2)?.into_iter().map(|o| r.u16(o)).collect();
        let submeshes = r.items(r.arr(28), 48)?.into_iter().map(|o| Submesh {
            id: r.u16(o), vstart: r.u16(o + 4) as u32, vcount: r.u16(o + 6),
            istart: r.u16(o + 8) as u32 + ((r.u16(o + 2) as u32) << 16),
            icount: r.u16(o + 10) as u32, bone_combo: r.u16(o + 14), center: r.v3(o + 20),
        }).collect();
        let batches = r.items(r.arr(36), 24)?.into_iter().map(|o| Batch {
            flags: r.u8(o), priority: r.u8(o + 1) as i8, shader: r.u16(o + 2), submesh: r.u16(o + 4), color: r.i16(o + 8),
            material: r.u16(o + 10), layer: r.u16(o + 12), tex_count: r.u16(o + 14), tex_combo: r.u16(o + 16), weight: r.u16(o + 20),
        }).collect();
        Ok(Skin { vertices, indices, submeshes, batches })
    }
}
